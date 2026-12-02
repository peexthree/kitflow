use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use image::{DynamicImage, Rgba, RgbaImage};
use lopdf::Document;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use tauri::AppHandle;
use tokio_util::sync::CancellationToken;

use crate::modules::{emit_job_progress, file_name_of, file_size, BatchTracker};
use crate::paths::{
    hidden_tokio_command, run_cancellable_command, unique_output_path, TempDirGuard,
};
use crate::state::{AppState, JobResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OfficeKind {
    Word,
    Excel,
    PowerPoint,
    PlainText,
}

fn classify_office_ext(path: &Path) -> Option<OfficeKind> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())?;
    match ext.as_str() {
        "doc" | "docx" | "rtf" | "odt" => Some(OfficeKind::Word),
        "xls" | "xlsx" | "xlsm" | "ods" | "csv" => Some(OfficeKind::Excel),
        "ppt" | "pptx" | "odp" => Some(OfficeKind::PowerPoint),
        "txt" => Some(OfficeKind::PlainText),
        _ => None,
    }
}

fn find_libreoffice_exe() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    for env_key in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
        if let Some(base) = std::env::var_os(env_key).map(PathBuf::from) {
            candidates.push(base.join("LibreOffice").join("program").join("soffice.exe"));
            candidates.push(
                base.join("Programs")
                    .join("LibreOffice")
                    .join("program")
                    .join("soffice.exe"),
            );
        }
    }
    for c in candidates {
        if c.is_file() {
            return Some(c);
        }
    }
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let exe = dir.join("soffice.exe");
            if exe.is_file() {
                return Some(exe);
            }
        }
    }
    None
}

async fn convert_via_libreoffice(
    soffice: &Path,
    src: &Path,
    out_pdf: &Path,
    state: &AppState,
    cancel: &CancellationToken,
) -> Result<(), String> {
    let tmp = TempDirGuard::new("lo_pdf")?;
    let mut cmd = hidden_tokio_command(soffice);
    cmd.arg("--headless")
        .arg("--norestore")
        .arg("--nolockcheck")
        .arg("--convert-to")
        .arg("pdf")
        .arg("--outdir")
        .arg(&tmp.path)
        .arg(src);

    let (code, _, stderr) = run_cancellable_command(cmd, state, cancel).await?;
    if code != 0 {
        let msg = stderr.lines().last().unwrap_or("ошибка LibreOffice");
        return Err(format!("LibreOffice ошибка: {msg}"));
    }

    let stem = src.file_stem().and_then(|s| s.to_str()).unwrap_or("output");
    let expected = tmp.path.join(format!("{stem}.pdf"));
    let produced = if expected.is_file() {
        expected
    } else {
        fs::read_dir(&tmp.path)
            .ok()
            .and_then(|entries| {
                entries
                    .flatten()
                    .map(|e| e.path())
                    .find(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf")))
            })
            .ok_or_else(|| "LibreOffice не создал PDF-файл".to_string())?
    };

    fs::copy(&produced, out_pdf).map_err(|e| format!("Ошибка сохранения PDF: {e}"))?;
    Ok(())
}

async fn convert_via_ms_office_com(
    kind: OfficeKind,
    src: &Path,
    out_pdf: &Path,
    state: &AppState,
    cancel: &CancellationToken,
) -> Result<(), String> {
    let script = match kind {
        OfficeKind::Word | OfficeKind::PlainText => {
            r#"
$ErrorActionPreference = 'Stop'
$word = $null
$doc = $null
try {
  $word = New-Object -ComObject Word.Application
  $word.Visible = $false
  $word.DisplayAlerts = 0
  $doc = $word.Documents.Open($env:KITFLOW_SRC, $false, $true)
  $doc.ExportAsFixedFormat($env:KITFLOW_DST, 17)
} finally {
  if ($doc -ne $null) { try { $doc.Close($false) } catch {}; [void][System.Runtime.InteropServices.Marshal]::ReleaseComObject($doc) }
  if ($word -ne $null) { try { $word.Quit($false) } catch {}; [void][System.Runtime.InteropServices.Marshal]::ReleaseComObject($word) }
}
"#
        }
        OfficeKind::Excel => {
            r#"
$ErrorActionPreference = 'Stop'
$excel = $null
$wb = $null
try {
  $excel = New-Object -ComObject Excel.Application
  $excel.Visible = $false
  $excel.DisplayAlerts = $false
  $wb = $excel.Workbooks.Open($env:KITFLOW_SRC, 0, $true)
  $wb.ExportAsFixedFormat(0, $env:KITFLOW_DST)
} finally {
  if ($wb -ne $null) { try { $wb.Close($false) } catch {}; [void][System.Runtime.InteropServices.Marshal]::ReleaseComObject($wb) }
  if ($excel -ne $null) { try { $excel.Quit() } catch {}; [void][System.Runtime.InteropServices.Marshal]::ReleaseComObject($excel) }
}
"#
        }
        OfficeKind::PowerPoint => {
            r#"
$ErrorActionPreference = 'Stop'
$ppt = $null
$pres = $null
try {
  $ppt = New-Object -ComObject PowerPoint.Application
  $pres = $ppt.Presentations.Open($env:KITFLOW_SRC, $true, $false, $false)
  $pres.SaveAs($env:KITFLOW_DST, 32)
} finally {
  if ($pres -ne $null) { try { $pres.Close() } catch {}; [void][System.Runtime.InteropServices.Marshal]::ReleaseComObject($pres) }
  if ($ppt -ne $null) { try { $ppt.Quit() } catch {}; [void][System.Runtime.InteropServices.Marshal]::ReleaseComObject($ppt) }
}
"#
        }
    };

    let mut cmd = hidden_tokio_command(Path::new("powershell.exe"));
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("KITFLOW_SRC", src)
        .env("KITFLOW_DST", out_pdf);

    let (code, _, stderr) = run_cancellable_command(cmd, state, cancel).await?;
    if code != 0 || !out_pdf.is_file() {
        let msg = stderr
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("Microsoft Office не установлен");
        return Err(format!("MS Office COM: {msg}"));
    }
    Ok(())
}

pub fn extract_docx_plain_text(path: &Path) -> Result<String, String> {
    let file = File::open(path).map_err(|e| format!("Не удалось открыть DOCX: {e}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| format!("Повреждённый DOCX архив: {e}"))?;
    let mut xml_file = archive
        .by_name("word/document.xml")
        .map_err(|_| "Внутри DOCX отсутствует word/document.xml".to_string())?;
    let mut xml = String::new();
    xml_file
        .read_to_string(&mut xml)
        .map_err(|e| format!("Ошибка чтения DOCX XML: {e}"))?;

    // Lightweight XML tag stripper preserving paragraphs (<w:p>) and line breaks (<w:br/>)
    let mut out = String::with_capacity(xml.len() / 3);
    let mut i = 0;
    let bytes = xml.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'<' {
            if let Some(rel_end) = xml[i..].find('>') {
                let tag = &xml[i + 1..i + rel_end];
                if tag.starts_with("/w:p") || tag.starts_with("w:br") || tag.starts_with("w:cr") {
                    out.push('\n');
                } else if tag.starts_with("w:tab") {
                    out.push_str("    ");
                }
                i += rel_end + 1;
                continue;
            }
        }
        if let Some(ch) = xml[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }

    let decoded = out
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'");
    Ok(decoded)
}

fn load_system_font_bytes() -> Result<Vec<u8>, String> {
    let win_dir = std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let fonts_dir = win_dir.join("Fonts");
    for candidate in ["segoeui.ttf", "arial.ttf", "tahoma.ttf", "calibri.ttf"] {
        let p = fonts_dir.join(candidate);
        if let Ok(bytes) = fs::read(&p) {
            return Ok(bytes);
        }
    }
    Err("Не найден системный шрифт для рендеринга текста в PDF".to_string())
}

fn measure_text_width(text: &str, font: &FontRef<'_>, scale: PxScale) -> f32 {
    let scaled = font.as_scaled(scale);
    let mut w = 0.0f32;
    let mut prev = None;
    for ch in text.chars() {
        let gid = font.glyph_id(ch);
        if let Some(p) = prev {
            w += scaled.kern(p, gid);
        }
        w += scaled.h_advance(gid);
        prev = Some(gid);
    }
    w
}

pub fn render_plain_text_to_pdf(text: &str, out_pdf: &Path) -> Result<(), String> {
    let font_bytes = load_system_font_bytes()?;
    let font = FontRef::try_from_slice(&font_bytes)
        .map_err(|e| format!("Ошибка загрузки шрифта: {e}"))?;

    // A4 at ~150 DPI: 1240 x 1754 px
    let page_w = 1240u32;
    let page_h = 1754u32;
    let margin_x = 96.0f32;
    let margin_y = 96.0f32;
    let max_line_w = page_w as f32 - margin_x * 2.0;
    let font_size = 24.0f32;
    let line_height = 34.0f32;
    let scale = PxScale::from(font_size);

    let mut wrapped_lines: Vec<String> = Vec::new();
    for raw_line in text.lines() {
        let line = raw_line.trim_end();
        if line.is_empty() {
            wrapped_lines.push(String::new());
            continue;
        }
        let mut current = String::new();
        for word in line.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_string()
            } else {
                format!("{current} {word}")
            };
            if measure_text_width(&candidate, &font, scale) <= max_line_w {
                current = candidate;
            } else {
                if !current.is_empty() {
                    wrapped_lines.push(current);
                }
                current = word.to_string();
            }
        }
        if !current.is_empty() {
            wrapped_lines.push(current);
        }
    }

    if wrapped_lines.is_empty() {
        wrapped_lines.push(String::new());
    }

    let lines_per_page = (((page_h as f32 - margin_y * 2.0) / line_height).floor() as usize).max(1);
    let mut page_docs: Vec<Document> = Vec::new();
    let scaled = font.as_scaled(scale);
    let ascent = scaled.ascent();

    for chunk in wrapped_lines.chunks(lines_per_page) {
        let mut canvas = RgbaImage::from_pixel(page_w, page_h, Rgba([255, 255, 255, 255]));
        for (idx, line) in chunk.iter().enumerate() {
            if line.is_empty() {
                continue;
            }
            let baseline_y = margin_y + (idx as f32) * line_height + ascent;
            let mut caret_x = margin_x;
            let mut prev = None;
            for ch in line.chars() {
                let gid = font.glyph_id(ch);
                if let Some(p) = prev {
                    caret_x += scaled.kern(p, gid);
                }
                let glyph = gid.with_scale_and_position(scale, ab_glyph::point(caret_x, baseline_y));
                if let Some(outlined) = font.outline_glyph(glyph) {
                    let bounds = outlined.px_bounds();
                    outlined.draw(|gx, gy, cov| {
                        let px = bounds.min.x as i32 + gx as i32;
                        let py = bounds.min.y as i32 + gy as i32;
                        if px >= 0 && py >= 0 && (px as u32) < page_w && (py as u32) < page_h {
                            let val = (255.0 * (1.0 - cov)).round().clamp(0.0, 255.0) as u8;
                            let dst = canvas.get_pixel_mut(px as u32, py as u32);
                            let min_c = dst.0[0].min(val);
                            *dst = Rgba([min_c, min_c, min_c, 255]);
                        }
                    });
                }
                caret_x += scaled.h_advance(gid);
                prev = Some(gid);
            }
        }
        let dyn_img = DynamicImage::ImageRgba8(canvas);
        page_docs.push(crate::modules::pdf::image_to_single_page_pdf(&dyn_img)?);
    }

    let mut merged = crate::modules::pdf::merge_documents_in_order(page_docs)?;
    merged
        .save(out_pdf)
        .map_err(|e| format!("Ошибка сохранения PDF: {e}"))?;
    Ok(())
}

pub async fn run_office_to_pdf(
    app: &AppHandle,
    state: &AppState,
    paths: Vec<String>,
    custom_output_dir: Option<String>,
) -> Result<JobResult, String> {
    if paths.is_empty() {
        return Err("Список файлов пуст".to_string());
    }

    let cancel = state.start_new_job_token();
    let total = paths.len();
    let mut tracker = BatchTracker::new(total);
    let libreoffice = find_libreoffice_exe();
    let mut used_fallback_notice = false;

    for (idx, raw) in paths.iter().enumerate() {
        if cancel.is_cancelled() {
            tracker.cancelled = true;
            break;
        }
        let src = Path::new(raw);
        let name = file_name_of(src);
        emit_job_progress(app, idx, total, &name, Some("office_to_pdf"));
        let in_bytes = file_size(src);

        let Some(kind) = classify_office_ext(src) else {
            tracker.record_skip(src, "Неподдерживаемый формат документа".to_string());
            continue;
        };
        if !src.is_file() {
            tracker.record_skip(src, "Файл не найден".to_string());
            continue;
        }

        let out_path = match unique_output_path(src, "", Some("pdf"), custom_output_dir.as_deref()) {
            Ok(p) => p,
            Err(e) => {
                tracker.record_skip(src, e);
                continue;
            }
        };

        // 1. Try Microsoft Office COM automation on Windows (highest layout fidelity)
        let mut ok = convert_via_ms_office_com(kind, src, &out_path, state, &cancel)
            .await
            .is_ok();

        if cancel.is_cancelled() {
            let _ = fs::remove_file(&out_path);
            tracker.cancelled = true;
            break;
        }

        // 2. Fallback to installed LibreOffice (soffice.exe)
        if !ok {
            if let Some(ref lo) = libreoffice {
                ok = convert_via_libreoffice(lo, src, &out_path, state, &cancel)
                    .await
                    .is_ok();
            }
        }

        if cancel.is_cancelled() {
            let _ = fs::remove_file(&out_path);
            tracker.cancelled = true;
            break;
        }

        // 3. Pure-Rust fallback for .txt and .docx when neither MS Office nor LibreOffice is installed
        if !ok {
            let ext = src
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_ascii_lowercase())
                .unwrap_or_default();

            if ext == "txt" || ext == "docx" {
                let is_docx = ext == "docx";
                let src_buf = src.to_path_buf();
                let out_buf = out_path.clone();
                let fallback_res = tokio::task::spawn_blocking(move || -> Result<(), String> {
                    let text = if is_docx {
                        extract_docx_plain_text(&src_buf)?
                    } else {
                        fs::read_to_string(&src_buf)
                            .map_err(|e| format!("Не удалось прочитать текстовый файл: {e}"))?
                    };
                    render_plain_text_to_pdf(&text, &out_buf)
                })
                .await
                .map_err(|e| format!("Ошибка потока конвертации: {e}"))
                .and_then(|r| r);

                match fallback_res {
                    Ok(()) => {
                        ok = true;
                        if is_docx {
                            used_fallback_notice = true;
                        }
                    }
                    Err(e) => {
                        let _ = fs::remove_file(&out_path);
                        tracker.record_skip(src, e);
                        continue;
                    }
                }
            } else {
                let _ = fs::remove_file(&out_path);
                tracker.record_skip(
                    src,
                    "Требуется установленный Microsoft Office или LibreOffice".to_string(),
                );
                continue;
            }
        }

        if ok && out_path.is_file() {
            tracker.record_success(in_bytes, &out_path);
        } else {
            let _ = fs::remove_file(&out_path);
            tracker.record_skip(src, "Не удалось конвертировать документ в PDF".to_string());
        }

        emit_job_progress(app, idx + 1, total, &name, Some("office_to_pdf"));
    }

    if used_fallback_notice {
        tracker.notice = Some(
            "MS Office / LibreOffice не найдены — DOCX сохранён в упрощённом текстовом виде"
                .to_string(),
        );
    }

    state.clear_job_token();
    Ok(tracker.finish(state))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn renders_text_to_valid_pdf() {
        let dir = TempDirGuard::new("test_office_pdf").unwrap();
        let out_pdf = dir.path.join("sample.pdf");
        render_plain_text_to_pdf("Привет, мир!\nВторая строка документа KITflow.", &out_pdf).unwrap();
        assert!(out_pdf.is_file());
        let doc = Document::load(&out_pdf).unwrap();
        assert_eq!(doc.get_pages().len(), 1);
    }

    #[test]
    fn extracts_docx_xml_paragraphs() {
        let dir = TempDirGuard::new("test_docx_xml").unwrap();
        let docx_path = dir.path.join("test.docx");
        let f = File::create(&docx_path).unwrap();
        let mut zip = zip::ZipWriter::new(f);
        let opts = zip::write::SimpleFileOptions::default();
        zip.start_file("word/document.xml", opts).unwrap();
        zip.write_all(
            br#"<w:document><w:body><w:p><w:r><w:t>Hello</w:t></w:r></w:p><w:p><w:r><w:t>World</w:t></w:r></w:p></w:body></w:document>"#,
        )
        .unwrap();
        zip.finish().unwrap();

        let text = extract_docx_plain_text(&docx_path).unwrap();
        assert!(text.contains("Hello"));
        assert!(text.contains("World"));
    }
}
