use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use image::codecs::jpeg::JpegEncoder;
use image::{ColorType, DynamicImage, GenericImageView, Rgba, RgbaImage};
use lopdf::content::{Content, Operation};
use lopdf::{dictionary, xobject, Dictionary, Document, Error as LopdfError, Object, ObjectId, Stream};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use tauri::AppHandle;

use crate::downloader::{ghostscript_exe_path, ghostscript_lib_paths};
use crate::modules::converter::{composite_onto_white, load_image_any};
use crate::modules::{emit_job_progress, file_name_of, file_size, BatchTracker};
use crate::paths::{
    hidden_tokio_command, run_cancellable_command, unique_folder_path, unique_output_path,
    TempDirGuard,
};
use crate::state::{AppState, JobResult};

fn is_pdf_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
}

fn load_pdf_checked(path: &Path) -> Result<Document, String> {
    let doc = Document::load(path).map_err(|e| match e {
        LopdfError::Decryption(_) => "PDF защищён паролем или зашифрован".to_string(),
        other => format!("Не удалось прочитать PDF ({other})"),
    })?;
    if doc.is_encrypted() {
        return Err("PDF защищён паролем".to_string());
    }
    if doc.get_pages().is_empty() {
        return Err("PDF не содержит страниц".to_string());
    }
    Ok(doc)
}

fn inherited_page_attribute(
    doc: &Document,
    page_id: ObjectId,
    key: &[u8],
) -> lopdf::Result<Option<Object>> {
    let mut current = page_id;
    let mut visited = HashSet::new();
    loop {
        if !visited.insert(current) {
            return Err(LopdfError::ReferenceCycle(current));
        }
        let node = doc.get_dictionary(current)?;
        if let Ok(value) = node.get(key) {
            match doc.dereference(value) {
                Ok((_, Object::Null)) | Err(LopdfError::ObjectNotFound(_)) => {}
                Ok(_) => return Ok(Some(value.clone())),
                Err(error) => return Err(error),
            }
        }
        match node.get(b"Parent") {
            Err(_) | Ok(Object::Null) => return Ok(None),
            Ok(parent) => current = parent.as_reference()?,
        }
    }
}

fn materialize_page_attributes(doc: &Document, page_id: ObjectId) -> lopdf::Result<Dictionary> {
    let mut page = doc.get_dictionary(page_id)?.clone();
    let media_box = inherited_page_attribute(doc, page_id, b"MediaBox")?
        .unwrap_or_else(|| Object::Array(vec![0.into(), 0.into(), 595.into(), 842.into()]));
    let crop_box =
        inherited_page_attribute(doc, page_id, b"CropBox")?.unwrap_or_else(|| media_box.clone());
    let resources = inherited_page_attribute(doc, page_id, b"Resources")?
        .unwrap_or_else(|| Object::Dictionary(Dictionary::new()));
    let rotation = inherited_page_attribute(doc, page_id, b"Rotate")?.unwrap_or(Object::Integer(0));
    page.set("MediaBox", media_box);
    page.set("CropBox", crop_box);
    page.set("Resources", resources);
    page.set("Rotate", rotation);
    Ok(page)
}

pub(crate) fn image_to_single_page_pdf(img: &DynamicImage) -> Result<Document, String> {
    let rgb = composite_onto_white(img);
    let (px_w, px_h) = rgb.dimensions();

    let mut jpg_bytes = Vec::new();
    JpegEncoder::new_with_quality(&mut jpg_bytes, 92)
        .encode(&rgb, px_w, px_h, ColorType::Rgb8.into())
        .map_err(|e| format!("Ошибка сжатия изображения для PDF: {e}"))?;

    // Scale page points cleanly (~150 DPI equivalent, bounded to standard readable PDF dimensions)
    let page_w = (px_w as f32 * 72.0 / 150.0).max(72.0);
    let page_h = (px_h as f32 * 72.0 / 150.0).max(72.0);

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();

    let img_stream = xobject::image_from(jpg_bytes)
        .map_err(|e| format!("Не удалось встроить изображение в PDF: {e}"))?;
    let img_id = doc.add_object(img_stream);
    let img_name = format!("Im{}", img_id.0);

    let content = Content {
        operations: vec![
            Operation::new(
                "cm",
                vec![
                    page_w.into(),
                    0.into(),
                    0.into(),
                    page_h.into(),
                    0.into(),
                    0.into(),
                ],
            ),
            Operation::new("Do", vec![Object::Name(img_name.as_bytes().to_vec())]),
        ],
    };
    let content_bytes = content
        .encode()
        .map_err(|e| format!("Ошибка кодирования страницы PDF: {e}"))?;
    let content_id = doc.add_object(Stream::new(dictionary! {}, content_bytes));

    let page_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "Contents" => content_id,
        "MediaBox" => vec![0.into(), 0.into(), page_w.into(), page_h.into()],
    });
    doc.add_xobject(page_id, img_name.as_bytes(), img_id)
        .map_err(|e| format!("Ошибка привязки XObject: {e}"))?;

    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Count" => 1,
            "Kids" => vec![Object::Reference(page_id)],
        }),
    );
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);
    Ok(doc)
}

pub(crate) fn merge_documents_in_order(docs: Vec<Document>) -> Result<Document, String> {
    if docs.is_empty() {
        return Err("Нет документов для склейки".to_string());
    }

    let mut max_id = 1;
    let mut ordered_pages: Vec<(ObjectId, Object)> = Vec::new();
    let mut all_objects: BTreeMap<ObjectId, Object> = BTreeMap::new();
    let mut merged = Document::with_version("1.5");

    for mut doc in docs {
        let page_ids: Vec<ObjectId> = doc.get_pages().into_values().collect();
        for pid in page_ids {
            let materialized = materialize_page_attributes(&doc, pid)
                .map_err(|e| format!("Ошибка чтения атрибутов страницы PDF: {e}"))?;
            doc.objects.insert(pid, Object::Dictionary(materialized));
        }

        doc.renumber_objects_with(max_id);
        max_id = doc.max_id + 1;

        for (_, obj_id) in doc.get_pages() {
            let page_obj = doc
                .get_object(obj_id)
                .map_err(|e| format!("Не найден объект страницы: {e}"))?
                .to_owned();
            ordered_pages.push((obj_id, page_obj));
        }
        all_objects.extend(doc.objects);
    }

    let mut catalog_object: Option<(ObjectId, Object)> = None;
    let mut pages_object: Option<(ObjectId, Object)> = None;

    for (object_id, object) in &all_objects {
        match object.type_name().unwrap_or(b"") {
            b"Catalog" => {
                if catalog_object.is_none() {
                    catalog_object = Some((*object_id, object.clone()));
                }
            }
            b"Pages" => {
                if let Ok(dict) = object.as_dict() {
                    let mut dict = dict.clone();
                    if let Some((_, ref prev)) = pages_object {
                        if let Ok(prev_dict) = prev.as_dict() {
                            dict.extend(prev_dict);
                        }
                    }
                    let id = pages_object.as_ref().map(|(id, _)| *id).unwrap_or(*object_id);
                    pages_object = Some((id, Object::Dictionary(dict)));
                }
            }
            b"Page" | b"Outlines" | b"Outline" => {}
            _ => {
                merged.objects.insert(*object_id, object.clone());
            }
        }
    }

    let (pages_id, pages_obj) = pages_object.ok_or_else(|| "Не найден корень /Pages".to_string())?;
    let (catalog_id, catalog_obj) =
        catalog_object.ok_or_else(|| "Не найден корень /Catalog".to_string())?;

    for (pid, pobj) in &ordered_pages {
        if let Ok(dict) = pobj.as_dict() {
            let mut dict = dict.clone();
            dict.set("Parent", pages_id);
            merged.objects.insert(*pid, Object::Dictionary(dict));
        }
    }

    if let Ok(dict) = pages_obj.as_dict() {
        let mut dict = dict.clone();
        dict.remove(b"Parent");
        for key in ["MediaBox", "CropBox", "Resources", "Rotate"] {
            dict.remove(key.as_bytes());
        }
        dict.set("Count", ordered_pages.len() as u32);
        dict.set(
            "Kids",
            ordered_pages
                .into_iter()
                .map(|(id, _)| Object::Reference(id))
                .collect::<Vec<_>>(),
        );
        merged.objects.insert(pages_id, Object::Dictionary(dict));
    }

    if let Ok(dict) = catalog_obj.as_dict() {
        let mut dict = dict.clone();
        dict.set("Pages", pages_id);
        dict.remove(b"Outlines");
        merged.objects.insert(catalog_id, Object::Dictionary(dict));
    }

    merged.trailer.set("Root", catalog_id);
    merged.max_id = merged.objects.keys().map(|id| id.0).max().unwrap_or(1);
    merged.renumber_objects();
    merged.adjust_zero_pages();
    merged.compress();
    Ok(merged)
}

pub async fn run_pdf_merge(
    app: &AppHandle,
    state: &AppState,
    paths: Vec<String>,
    output_dir: Option<String>,
) -> Result<JobResult, String> {
    if paths.is_empty() {
        return Err("Список файлов пуст".to_string());
    }

    let cancel = state.start_new_job_token();
    let total = paths.len();
    let mut tracker = BatchTracker::new(total);
    let mut docs = Vec::new();
    let mut total_in: u64 = 0;

    for (idx, raw) in paths.iter().enumerate() {
        if cancel.is_cancelled() {
            tracker.cancelled = true;
            state.clear_job_token();
            return Ok(tracker.finish(state));
        }
        let p = Path::new(raw);
        let name = file_name_of(p);
        emit_job_progress(app, idx, total, &name, Some("merging"));
        let sz = file_size(p);

        if is_pdf_file(p) {
            let p_buf = p.to_path_buf();
            match tokio::task::spawn_blocking(move || load_pdf_checked(&p_buf))
                .await
                .map_err(|e| format!("{e}"))
                .and_then(|r| r)
            {
                Ok(doc) => {
                    total_in = total_in.saturating_add(sz);
                    docs.push(doc);
                }
                Err(e) => tracker.record_skip(p, e),
            }
        } else {
            match load_image_any(p, state, &cancel).await {
                Ok(img) => {
                    match tokio::task::spawn_blocking(move || image_to_single_page_pdf(&img))
                        .await
                        .map_err(|e| format!("{e}"))
                        .and_then(|r| r)
                    {
                        Ok(doc) => {
                            total_in = total_in.saturating_add(sz);
                            docs.push(doc);
                        }
                        Err(e) => tracker.record_skip(p, e),
                    }
                }
                Err(e) => {
                    if cancel.is_cancelled() {
                        tracker.cancelled = true;
                        state.clear_job_token();
                        return Ok(tracker.finish(state));
                    }
                    tracker.record_skip(p, e);
                }
            }
        }
        emit_job_progress(app, idx + 1, total, &name, Some("merging"));
    }

    if docs.is_empty() {
        state.clear_job_token();
        return Ok(tracker.finish(state));
    }

    let first_src = Path::new(&paths[0]);
    let out_path = unique_output_path(first_src, "_merged", Some("pdf"), output_dir.as_deref())?;
    let out_clone = out_path.clone();
    let merged_count = docs.len();

    tokio::task::spawn_blocking(move || -> Result<(), String> {
        let mut merged = merge_documents_in_order(docs)?;
        merged
            .save(&out_clone)
            .map_err(|e| format!("Не удалось сохранить объединённый PDF: {e}"))?;
        Ok(())
    })
    .await
    .map_err(|e| format!("Ошибка потока: {e}"))??;

    tracker.total_input_bytes = total_in;
    tracker.total_output_bytes = crate::modules::file_size(&out_path);
    tracker.output_paths.push(out_path.to_string_lossy().to_string());
    tracker.processed_count = merged_count;

    state.clear_job_token();
    Ok(tracker.finish(state))
}

fn configure_gs_cmd(gs_exe: &Path) -> tokio::process::Command {
    let mut cmd = hidden_tokio_command(gs_exe);
    let libs = ghostscript_lib_paths();
    if !libs.is_empty() {
        let joined = libs
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect::<Vec<_>>()
            .join(";");
        cmd.env("GS_LIB", joined);
    }
    cmd
}

pub async fn run_pdf_compress(
    app: &AppHandle,
    state: &AppState,
    paths: Vec<String>,
    target_mb: f64,
    custom_output_dir: Option<String>,
) -> Result<JobResult, String> {
    let gs = ghostscript_exe_path();
    if !gs.is_file() {
        return Err("Движок Ghostscript не загружен".to_string());
    }

    let cancel = state.start_new_job_token();
    let total = paths.len();
    let mut tracker = BatchTracker::new(total);
    let target_bytes = ((target_mb.max(0.2)) * 1024.0 * 1024.0) as u64;
    let mut notices: Vec<String> = Vec::new();

    // Compression ladder per Section 4 Module 1
    struct Preset {
        pdf_setting: &'static str,
        dpi: Option<u32>,
    }
    let ladder = [
        Preset { pdf_setting: "/ebook", dpi: None },
        Preset { pdf_setting: "/screen", dpi: None },
        Preset { pdf_setting: "/screen", dpi: Some(150) },
        Preset { pdf_setting: "/screen", dpi: Some(110) },
        Preset { pdf_setting: "/screen", dpi: Some(72) },
    ];

    for (idx, raw) in paths.iter().enumerate() {
        if cancel.is_cancelled() {
            tracker.cancelled = true;
            break;
        }
        let src = Path::new(raw);
        let name = file_name_of(src);
        emit_job_progress(app, idx, total, &name, Some("compressing"));

        let in_bytes = file_size(src);
        if in_bytes == 0 {
            tracker.record_skip(src, "Файл пуст или не найден".to_string());
            continue;
        }

        // Verify valid & non-encrypted PDF first
        let src_check = src.to_path_buf();
        if let Err(reason) = tokio::task::spawn_blocking(move || load_pdf_checked(&src_check).map(|_| ()))
            .await
            .map_err(|e| format!("{e}"))
            .and_then(|r| r)
        {
            tracker.record_skip(src, reason);
            continue;
        }

        let suffix = if (target_mb.fract()).abs() < 0.01 {
            format!("_{}mb", target_mb as u64)
        } else {
            format!("_{:.1}mb", target_mb)
        };

        if in_bytes <= target_bytes {
            notices.push(format!(
                "{name} уже меньше {:.1} МБ ({:.2} МБ) — сохранён без потери качества",
                target_mb,
                in_bytes as f64 / (1024.0 * 1024.0)
            ));
            let out_path = match unique_output_path(src, &suffix, Some("pdf"), custom_output_dir.as_deref()) {
                Ok(p) => p,
                Err(e) => {
                    tracker.record_skip(src, e);
                    continue;
                }
            };
            if let Err(e) = fs::copy(src, &out_path) {
                tracker.record_skip(src, format!("Не удалось скопировать файл: {e}"));
                continue;
            }
            tracker.record_success(in_bytes, &out_path);
            emit_job_progress(app, idx + 1, total, &name, Some("compressing"));
            continue;
        }

        let tmp = match TempDirGuard::new("pdf_compress") {
            Ok(t) => t,
            Err(e) => {
                tracker.record_skip(src, e);
                continue;
            }
        };

        let mut best_attempt: Option<(PathBuf, u64)> = None;
        let mut failed_reason: Option<String> = None;

        for (step_idx, preset) in ladder.iter().enumerate() {
            if cancel.is_cancelled() {
                tracker.cancelled = true;
                break;
            }
            let attempt_path = tmp.path.join(format!("attempt_{step_idx}.pdf"));
            let mut cmd = configure_gs_cmd(&gs);
            cmd.arg("-sDEVICE=pdfwrite")
                .arg("-dCompatibilityLevel=1.4")
                .arg("-dNOPAUSE")
                .arg("-dQUIET")
                .arg("-dBATCH")
                .arg(format!("-dPDFSETTINGS={}", preset.pdf_setting));

            if let Some(dpi) = preset.dpi {
                cmd.arg("-dDownsampleColorImages=true")
                    .arg("-dDownsampleGrayImages=true")
                    .arg("-dDownsampleMonoImages=true")
                    .arg(format!("-dColorImageResolution={dpi}"))
                    .arg(format!("-dGrayImageResolution={dpi}"))
                    .arg(format!("-dMonoImageResolution={dpi}"));
            }

            cmd.arg(format!("-sOutputFile={}", attempt_path.to_string_lossy()))
                .arg(src);

            match run_cancellable_command(cmd, state, &cancel).await {
                Ok((0, _, _)) if attempt_path.is_file() => {
                    let sz = file_size(&attempt_path);
                    if best_attempt
                        .as_ref()
                        .map_or(true, |(_, prev_sz)| sz < *prev_sz)
                    {
                        best_attempt = Some((attempt_path.clone(), sz));
                    }
                    if sz <= target_bytes {
                        break;
                    }
                }
                Ok((_, _, stderr)) => {
                    let msg = stderr.lines().last().unwrap_or("ошибка Ghostscript");
                    failed_reason = Some(format!("Ghostscript ошибка: {msg}"));
                    break;
                }
                Err(e) => {
                    if cancel.is_cancelled() {
                        tracker.cancelled = true;
                    } else {
                        failed_reason = Some(e);
                    }
                    break;
                }
            }
        }

        if tracker.cancelled {
            break;
        }

        if let Some((best_path, best_sz)) = best_attempt {
            let out_path = match unique_output_path(src, &suffix, Some("pdf"), custom_output_dir.as_deref()) {
                Ok(p) => p,
                Err(e) => {
                    tracker.record_skip(src, e);
                    continue;
                }
            };
            if let Err(e) = fs::copy(&best_path, &out_path) {
                tracker.record_skip(src, format!("Не удалось записать результат: {e}"));
                continue;
            }
            if best_sz > target_bytes {
                notices.push(format!(
                    "{name}: минимальный размер после 72 DPI — {:.2} МБ",
                    best_sz as f64 / (1024.0 * 1024.0)
                ));
            }
            tracker.record_success(in_bytes, &out_path);
        } else {
            tracker.record_skip(
                src,
                failed_reason.unwrap_or_else(|| "Не удалось сжать PDF".to_string()),
            );
        }

        emit_job_progress(app, idx + 1, total, &name, Some("compressing"));
    }

    if !notices.is_empty() {
        tracker.notice = Some(notices.join(" • "));
    }
    state.clear_job_token();
    Ok(tracker.finish(state))
}

fn parse_page_ranges(range_str: &str, max_page: usize) -> Result<Vec<usize>, String> {
    let mut selected = Vec::new();
    let mut seen = HashSet::new();
    for part in range_str.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some((start_s, end_s)) = trimmed.split_once('-') {
            let start: usize = start_s
                .trim()
                .parse()
                .map_err(|_| format!("Неверный номер страницы: {start_s}"))?;
            let end: usize = end_s
                .trim()
                .parse()
                .map_err(|_| format!("Неверный номер страницы: {end_s}"))?;
            if start == 0 || end == 0 || start > end || end > max_page {
                return Err(format!("Некорректный диапазон страниц: {trimmed} (всего {max_page})"));
            }
            for p in start..=end {
                if seen.insert(p) {
                    selected.push(p);
                }
            }
        } else {
            let p: usize = trimmed
                .parse()
                .map_err(|_| format!("Неверный номер страницы: {trimmed}"))?;
            if p == 0 || p > max_page {
                return Err(format!("Страница {p} вне диапазона 1..={max_page}"));
            }
            if seen.insert(p) {
                selected.push(p);
            }
        }
    }
    if selected.is_empty() {
        return Err("Не указаны страницы для разделения".to_string());
    }
    Ok(selected)
}

pub async fn run_pdf_split(
    app: &AppHandle,
    state: &AppState,
    path: String,
    as_images: bool,
    page_range: Option<String>,
    custom_output_dir: Option<String>,
) -> Result<JobResult, String> {
    let cancel = state.start_new_job_token();
    let src = Path::new(&path);
    let name = file_name_of(src);
    let in_bytes = file_size(src);
    let mut tracker = BatchTracker::new(1);

    emit_job_progress(app, 0, 1, &name, Some("splitting"));

    let src_check = src.to_path_buf();
    let doc = match tokio::task::spawn_blocking(move || load_pdf_checked(&src_check))
        .await
        .map_err(|e| format!("{e}"))
        .and_then(|r| r)
    {
        Ok(d) => d,
        Err(e) => {
            tracker.record_skip(src, e);
            state.clear_job_token();
            return Ok(tracker.finish(state));
        }
    };

    let out_dir = unique_folder_path(src, "_pages", custom_output_dir.as_deref())?;

    if as_images {
        let gs = ghostscript_exe_path();
        if !gs.is_file() {
            let _ = fs::remove_dir_all(&out_dir);
            state.clear_job_token();
            return Err("Движок Ghostscript не загружен".to_string());
        }
        let pattern = out_dir.join("page_%03d.png");
        let mut cmd = configure_gs_cmd(&gs);
        cmd.arg("-dNOPAUSE")
            .arg("-dBATCH")
            .arg("-dQUIET")
            .arg("-sDEVICE=png16m")
            .arg("-r150")
            .arg(format!("-sOutputFile={}", pattern.to_string_lossy()))
            .arg(src);

        match run_cancellable_command(cmd, state, &cancel).await {
            Ok((0, _, _)) => {
                tracker.record_success(in_bytes, &out_dir);
            }
            Ok((_, _, stderr)) => {
                let _ = fs::remove_dir_all(&out_dir);
                let msg = stderr.lines().last().unwrap_or("ошибка рендеринга PNG");
                tracker.record_skip(src, format!("Ghostscript ошибка: {msg}"));
            }
            Err(e) => {
                let _ = fs::remove_dir_all(&out_dir);
                if cancel.is_cancelled() {
                    tracker.cancelled = true;
                } else {
                    tracker.record_skip(src, e);
                }
            }
        }
    } else {
        let out_dir_clone = out_dir.clone();
        let all_pages: Vec<u32> = doc.get_pages().keys().copied().collect();
        let target_indices = match page_range.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(r) => parse_page_ranges(r, all_pages.len())?,
            None => (1..=all_pages.len()).collect(),
        };
        let split_res = tokio::task::spawn_blocking(move || -> Result<(), String> {
            for one_based in target_indices {
                let page_num = all_pages[one_based - 1];
                let mut single = doc.clone();
                let to_delete: Vec<u32> = single
                    .get_pages()
                    .keys()
                    .copied()
                    .filter(|p| *p != page_num)
                    .collect();
                single.delete_pages(&to_delete);
                single.prune_objects();
                single.compress();
                let page_path = out_dir_clone.join(format!("page_{:03}.pdf", one_based));
                single
                    .save(&page_path)
                    .map_err(|e| format!("Ошибка сохранения страницы {one_based}: {e}"))?;
            }
            Ok(())
        })
        .await
        .map_err(|e| format!("Ошибка потока: {e}"))
        .and_then(|r| r);

        match split_res {
            Ok(()) => tracker.record_success(in_bytes, &out_dir),
            Err(e) => {
                let _ = fs::remove_dir_all(&out_dir);
                tracker.record_skip(src, e);
            }
        }
    }

    emit_job_progress(app, 1, 1, &name, Some("splitting"));
    state.clear_job_token();
    Ok(tracker.finish(state))
}

fn load_system_cyrillic_font() -> Result<Vec<u8>, String> {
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
    Err("Не найден системный шрифт с поддержкой кириллицы".to_string())
}

fn render_text_stamp(text: &str, font: &FontRef<'_>, font_size: f32) -> RgbaImage {
    let scale = PxScale::from(font_size);
    let scaled = font.as_scaled(scale);

    let mut width_f: f32 = 0.0;
    let mut prev_glyph = None;
    for ch in text.chars() {
        let gid = font.glyph_id(ch);
        if let Some(prev) = prev_glyph {
            width_f += scaled.kern(prev, gid);
        }
        width_f += scaled.h_advance(gid);
        prev_glyph = Some(gid);
    }

    let ascent = scaled.ascent();
    let descent = scaled.descent().abs();
    let pad = 8;
    let w = (width_f.ceil() as u32 + pad * 2).max(16);
    let h = ((ascent + descent).ceil() as u32 + pad * 2).max(16);

    let mut stamp = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
    let mut caret_x = pad as f32;
    let baseline_y = pad as f32 + ascent;
    let mut prev = None;

    for ch in text.chars() {
        let gid = font.glyph_id(ch);
        if let Some(p) = prev {
            caret_x += scaled.kern(p, gid);
        }
        let glyph = gid.with_scale_and_position(scale, ab_glyph::point(caret_x, baseline_y));
        if let Some(outlined) = font.outline_glyph(glyph) {
            let bounds = outlined.px_bounds();
            outlined.draw(|gx, gy, coverage| {
                let px = bounds.min.x as i32 + gx as i32;
                let py = bounds.min.y as i32 + gy as i32;
                if px >= 0 && py >= 0 && (px as u32) < w && (py as u32) < h {
                    let a = (coverage * 76.0).round().clamp(0.0, 255.0) as u8;
                    if a > 0 {
                        // Subtle crimson-slate ink visible on white paper and dark scans
                        stamp.put_pixel(px as u32, py as u32, Rgba([165, 32, 42, a]));
                    }
                }
            });
        }
        caret_x += scaled.h_advance(gid);
        prev = Some(gid);
    }
    stamp
}

fn draw_rotated_watermark_grid(canvas: &mut RgbaImage, text: &str, font: &FontRef<'_>) {
    let (cw, ch) = canvas.dimensions();
    let font_size = (cw.min(ch) as f32 * 0.032).clamp(18.0, 44.0);
    let stamp = render_text_stamp(text, font, font_size);
    let (sw, sh) = stamp.dimensions();

    let angle: f32 = -32.0_f32.to_radians();
    let cos_a = angle.cos();
    let sin_a = angle.sin();

    // Tile across canvas with generous spacing
    let step_x = (sw as i32 + 90).max(180);
    let step_y = (sh as i32 + 120).max(160);

    let scx = sw as f32 / 2.0;
    let scy = sh as f32 / 2.0;
    let bound_radius = ((sw as f32).hypot(sh as f32) / 2.0).ceil() as i32 + 2;

    let mut row = 0;
    let mut ty = -bound_radius;
    while ty < ch as i32 + bound_radius {
        let row_offset = if row % 2 == 1 { step_x / 2 } else { 0 };
        let mut tx = -bound_radius + row_offset;
        while tx < cw as i32 + bound_radius {
            let y_start = (ty - bound_radius).max(0);
            let y_end = (ty + bound_radius).min(ch as i32 - 1);
            let x_start = (tx - bound_radius).max(0);
            let x_end = (tx + bound_radius).min(cw as i32 - 1);

            for cy in y_start..=y_end {
                let dy = cy as f32 - ty as f32;
                for cx in x_start..=x_end {
                    let dx = cx as f32 - tx as f32;
                    let sx = dx * cos_a + dy * sin_a + scx;
                    let sy = -dx * sin_a + dy * cos_a + scy;
                    let ix = sx.floor() as i32;
                    let iy = sy.floor() as i32;
                    if ix >= 0 && iy >= 0 && (ix as u32) < sw && (iy as u32) < sh {
                        let src_px = stamp.get_pixel(ix as u32, iy as u32);
                        let sa = src_px.0[3] as f32 / 255.0;
                        if sa > 0.005 {
                            let dst_px = canvas.get_pixel_mut(cx as u32, cy as u32);
                            let inv = 1.0 - sa;
                            dst_px.0[0] = (src_px.0[0] as f32 * sa + dst_px.0[0] as f32 * inv)
                                .round()
                                .clamp(0.0, 255.0) as u8;
                            dst_px.0[1] = (src_px.0[1] as f32 * sa + dst_px.0[1] as f32 * inv)
                                .round()
                                .clamp(0.0, 255.0) as u8;
                            dst_px.0[2] = (src_px.0[2] as f32 * sa + dst_px.0[2] as f32 * inv)
                                .round()
                                .clamp(0.0, 255.0) as u8;
                            dst_px.0[3] = 255;
                        }
                    }
                }
            }
            tx += step_x;
        }
        ty += step_y;
        row += 1;
    }
}

fn build_watermark_overlay_png_and_smask(
    w: u32,
    h: u32,
    text: &str,
    font: &FontRef<'_>,
) -> (Vec<u8>, Vec<u8>) {
    let mut overlay = RgbaImage::from_pixel(w, h, Rgba([0, 0, 0, 0]));
    let font_size = (w.min(h) as f32 * 0.036).clamp(16.0, 40.0);
    let stamp = render_text_stamp(text, font, font_size);
    let (sw, sh) = stamp.dimensions();
    let angle: f32 = -32.0_f32.to_radians();
    let cos_a = angle.cos();
    let sin_a = angle.sin();
    let step_x = (sw as i32 + 80).max(160);
    let step_y = (sh as i32 + 100).max(140);
    let scx = sw as f32 / 2.0;
    let scy = sh as f32 / 2.0;
    let bound_r = ((sw as f32).hypot(sh as f32) / 2.0).ceil() as i32 + 2;

    let mut row = 0;
    let mut ty = -bound_r;
    while ty < h as i32 + bound_r {
        let row_offset = if row % 2 == 1 { step_x / 2 } else { 0 };
        let mut tx = -bound_r + row_offset;
        while tx < w as i32 + bound_r {
            for cy in (ty - bound_r).max(0)..=(ty + bound_r).min(h as i32 - 1) {
                let dy = cy as f32 - ty as f32;
                for cx in (tx - bound_r).max(0)..=(tx + bound_r).min(w as i32 - 1) {
                    let dx = cx as f32 - tx as f32;
                    let sx = (dx * cos_a + dy * sin_a + scx).floor() as i32;
                    let sy = (-dx * sin_a + dy * cos_a + scy).floor() as i32;
                    if sx >= 0 && sy >= 0 && (sx as u32) < sw && (sy as u32) < sh {
                        let px = stamp.get_pixel(sx as u32, sy as u32);
                        if px.0[3] > 0 {
                            overlay.put_pixel(cx as u32, cy as u32, *px);
                        }
                    }
                }
            }
            tx += step_x;
        }
        ty += step_y;
        row += 1;
    }

    let mut rgb = Vec::with_capacity((w * h * 3) as usize);
    let mut alpha = Vec::with_capacity((w * h) as usize);
    for px in overlay.pixels() {
        rgb.extend_from_slice(&px.0[..3]);
        alpha.push(px.0[3]);
    }
    (rgb, alpha)
}

pub async fn run_pdf_watermark(
    app: &AppHandle,
    state: &AppState,
    paths: Vec<String>,
    text: String,
    flatten: bool,
    custom_output_dir: Option<String>,
) -> Result<JobResult, String> {
    let clean_text = if text.trim().is_empty() {
        format!("Копия, {}", chrono::Local::now().format("%d.%m.%Y"))
    } else {
        text.trim().to_string()
    };

    if flatten && !ghostscript_exe_path().is_file() {
        return Err("Для сплющивания страниц PDF требуется движок Ghostscript".to_string());
    }

    let font_bytes = load_system_cyrillic_font()?;
    let cancel = state.start_new_job_token();
    let total = paths.len();
    let mut tracker = BatchTracker::new(total);

    for (idx, raw) in paths.iter().enumerate() {
        if cancel.is_cancelled() {
            tracker.cancelled = true;
            break;
        }
        let src = Path::new(raw);
        let name = file_name_of(src);
        emit_job_progress(app, idx, total, &name, Some("watermark"));
        let in_bytes = file_size(src);

        let src_check = src.to_path_buf();
        let doc_res = tokio::task::spawn_blocking(move || load_pdf_checked(&src_check))
            .await
            .map_err(|e| format!("{e}"))
            .and_then(|r| r);

        let doc = match doc_res {
            Ok(d) => d,
            Err(e) => {
                tracker.record_skip(src, e);
                continue;
            }
        };

        let out_path = match unique_output_path(src, "_watermarked", Some("pdf"), custom_output_dir.as_deref()) {
            Ok(p) => p,
            Err(e) => {
                tracker.record_skip(src, e);
                continue;
            }
        };

        if flatten {
            let tmp = match TempDirGuard::new("pdf_wm") {
                Ok(t) => t,
                Err(e) => {
                    tracker.record_skip(src, e);
                    continue;
                }
            };
            let pattern = tmp.path.join("page_%04d.png");
            let mut cmd = configure_gs_cmd(&ghostscript_exe_path());
            cmd.arg("-dNOPAUSE")
                .arg("-dBATCH")
                .arg("-dQUIET")
                .arg("-sDEVICE=png16m")
                .arg("-r150")
                .arg(format!("-sOutputFile={}", pattern.to_string_lossy()))
                .arg(src);

            match run_cancellable_command(cmd, state, &cancel).await {
                Ok((0, _, _)) => {}
                Ok((_, _, stderr)) => {
                    let msg = stderr.lines().last().unwrap_or("ошибка рендеринга страниц");
                    tracker.record_skip(src, format!("Ghostscript ошибка: {msg}"));
                    continue;
                }
                Err(e) => {
                    if cancel.is_cancelled() {
                        tracker.cancelled = true;
                        break;
                    }
                    tracker.record_skip(src, e);
                    continue;
                }
            }

            let mut page_pngs: Vec<PathBuf> = fs::read_dir(&tmp.path)
                .map(|entries| {
                    entries
                        .flatten()
                        .map(|e| e.path())
                        .filter(|p| p.extension().is_some_and(|e| e == "png"))
                        .collect()
                })
                .unwrap_or_default();
            page_pngs.sort();

            if page_pngs.is_empty() {
                tracker.record_skip(src, "Не удалось растеризовать страницы PDF".to_string());
                continue;
            }

            let wm_text = clean_text.clone();
            let f_bytes = font_bytes.clone();
            let out_clone = out_path.clone();

            let build_res = tokio::task::spawn_blocking(move || -> Result<(), String> {
                let font = FontRef::try_from_slice(&f_bytes)
                    .map_err(|e| format!("Ошибка загрузки шрифта: {e}"))?;
                let mut page_docs = Vec::with_capacity(page_pngs.len());

                for png_path in page_pngs {
                    let img = image::open(&png_path)
                        .map_err(|e| format!("Ошибка чтения растра страницы: {e}"))?;
                    let mut rgba = img.to_rgba8();
                    draw_rotated_watermark_grid(&mut rgba, &wm_text, &font);

                    let dyn_img = DynamicImage::ImageRgba8(rgba);
                    page_docs.push(image_to_single_page_pdf(&dyn_img)?);
                }

                let mut flattened_doc = merge_documents_in_order(page_docs)?;
                flattened_doc
                    .save(&out_clone)
                    .map_err(|e| format!("Ошибка сохранения защищённого PDF: {e}"))?;
                Ok(())
            })
            .await
            .map_err(|e| format!("Ошибка потока: {e}"))
            .and_then(|r| r);

            match build_res {
                Ok(()) => tracker.record_success(in_bytes, &out_path),
                Err(e) => {
                    let _ = fs::remove_file(&out_path);
                    tracker.record_skip(src, e);
                }
            }
        } else {
            // Non-flattened mode: stamp transparent watermark XObject on each page
            let wm_text = clean_text.clone();
            let f_bytes = font_bytes.clone();
            let out_clone = out_path.clone();

            let stamp_res = tokio::task::spawn_blocking(move || -> Result<(), String> {
                let font = FontRef::try_from_slice(&f_bytes)
                    .map_err(|e| format!("Ошибка загрузки шрифта: {e}"))?;
                let mut doc = doc;
                let mut cached_xobj: std::collections::HashMap<(u32, u32), ObjectId> =
                    std::collections::HashMap::new();

                let page_ids: Vec<ObjectId> = doc.get_pages().into_values().collect();
                for page_id in page_ids {
                    let box_arr = inherited_page_attribute(&doc, page_id, b"CropBox")
                        .ok()
                        .flatten()
                        .or_else(|| {
                            inherited_page_attribute(&doc, page_id, b"MediaBox")
                                .ok()
                                .flatten()
                        })
                        .and_then(|o| o.as_array().ok().cloned())
                        .unwrap_or_else(|| vec![0.into(), 0.into(), 595.into(), 842.into()]);
                    let x0 = box_arr.first().and_then(|o| o.as_float().ok()).unwrap_or(0.0);
                    let y0 = box_arr.get(1).and_then(|o| o.as_float().ok()).unwrap_or(0.0);
                    let x1 = box_arr.get(2).and_then(|o| o.as_float().ok()).unwrap_or(595.0);
                    let y1 = box_arr.get(3).and_then(|o| o.as_float().ok()).unwrap_or(842.0);
                    let page_w = (x1 - x0).abs().max(72.0);
                    let page_h = (y1 - y0).abs().max(72.0);

                    let rotate = inherited_page_attribute(&doc, page_id, b"Rotate")
                        .ok()
                        .flatten()
                        .and_then(|o| o.as_i64().ok())
                        .unwrap_or(0)
                        .rem_euclid(360);

                    // Match aspect ratio of the page so text is never stretched
                    let is_landscape = (page_w > page_h) ^ (rotate == 90 || rotate == 270);
                    let (w, h) = if is_landscape {
                        (1123u32, 794u32)
                    } else {
                        (794u32, 1123u32)
                    };

                    let img_id = if let Some(&id) = cached_xobj.get(&(w, h)) {
                        id
                    } else {
                        let (rgb, alpha) =
                            build_watermark_overlay_png_and_smask(w, h, &wm_text, &font);

                        let mut smask_dict = Dictionary::new();
                        smask_dict.set("Type", Object::Name(b"XObject".to_vec()));
                        smask_dict.set("Subtype", Object::Name(b"Image".to_vec()));
                        smask_dict.set("Width", w as i64);
                        smask_dict.set("Height", h as i64);
                        smask_dict.set("ColorSpace", Object::Name(b"DeviceGray".to_vec()));
                        smask_dict.set("BitsPerComponent", 8);
                        let mut smask_stream = Stream::new(smask_dict, alpha);
                        let _ = smask_stream.compress();
                        let smask_id = doc.add_object(smask_stream);

                        let mut img_dict = Dictionary::new();
                        img_dict.set("Type", Object::Name(b"XObject".to_vec()));
                        img_dict.set("Subtype", Object::Name(b"Image".to_vec()));
                        img_dict.set("Width", w as i64);
                        img_dict.set("Height", h as i64);
                        img_dict.set("ColorSpace", Object::Name(b"DeviceRGB".to_vec()));
                        img_dict.set("BitsPerComponent", 8);
                        img_dict.set("SMask", smask_id);
                        let mut img_stream = Stream::new(img_dict, rgb);
                        let _ = img_stream.compress();
                        let id = doc.add_object(img_stream);
                        cached_xobj.insert((w, h), id);
                        id
                    };

                    let xobj_name = format!("Wm{}", img_id.0);
                    doc.add_xobject(page_id, xobj_name.as_bytes(), img_id)
                        .map_err(|e| format!("Ошибка добавления водяного знака: {e}"))?;

                    let mut existing = doc.get_page_content(page_id);
                    let overlay_content = Content {
                        operations: vec![
                            Operation::new("q", vec![]),
                            Operation::new(
                                "cm",
                                vec![
                                    page_w.into(),
                                    0.into(),
                                    0.into(),
                                    page_h.into(),
                                    x0.min(x1).into(),
                                    y0.min(y1).into(),
                                ],
                            ),
                            Operation::new("Do", vec![Object::Name(xobj_name.into_bytes())]),
                            Operation::new("Q", vec![]),
                        ],
                    };
                    let encoded = overlay_content.encode().unwrap_or_default();
                    existing.push(b'\n');
                    existing.extend_from_slice(&encoded);
                    doc.change_page_content(page_id, existing)
                        .map_err(|e| format!("Ошибка обновления контента страницы: {e}"))?;
                }

                doc.compress();
                doc.save(&out_clone)
                    .map_err(|e| format!("Ошибка сохранения PDF: {e}"))?;
                Ok(())
            })
            .await
            .map_err(|e| format!("Ошибка потока: {e}"))
            .and_then(|r| r);

            match stamp_res {
                Ok(()) => tracker.record_success(in_bytes, &out_path),
                Err(e) => {
                    let _ = fs::remove_file(&out_path);
                    tracker.record_skip(src, e);
                }
            }
        }

        emit_job_progress(app, idx + 1, total, &name, Some("watermark"));
    }

    state.clear_job_token();
    Ok(tracker.finish(state))
}

#[allow(dead_code)]
fn _unused_cursor(_c: Cursor<Vec<u8>>, _img: &DynamicImage) -> (u32, u32) {
    _img.dimensions()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_preserves_page_count() {
        let img1 = DynamicImage::ImageRgb8(image::RgbImage::from_pixel(100, 100, image::Rgb([255, 0, 0])));
        let img2 = DynamicImage::ImageRgb8(image::RgbImage::from_pixel(120, 80, image::Rgb([0, 255, 0])));
        let d1 = image_to_single_page_pdf(&img1).unwrap();
        let d2 = image_to_single_page_pdf(&img2).unwrap();
        let merged = merge_documents_in_order(vec![d1, d2]).unwrap();
        assert_eq!(merged.get_pages().len(), 2);
    }

    #[test]
    fn cyrillic_watermark_renders_visible_pixels() {
        let font_bytes = load_system_cyrillic_font().unwrap();
        let font = FontRef::try_from_slice(&font_bytes).unwrap();
        let mut canvas = RgbaImage::from_pixel(400, 400, Rgba([255, 255, 255, 255]));
        draw_rotated_watermark_grid(&mut canvas, "Копия для ООО Тест, 02.12.2026", &font);
        let modified = canvas.pixels().filter(|p| p.0[0] < 250 || p.0[1] < 250 || p.0[2] < 250).count();
        assert!(modified > 500, "Watermark did not render enough pixels: {modified}");
    }
}
