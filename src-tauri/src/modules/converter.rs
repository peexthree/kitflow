use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::codecs::webp::WebPEncoder;
use image::{ColorType, DynamicImage, ImageEncoder, ImageReader, Rgba, RgbaImage};
use img_parts::jpeg::Jpeg;
use img_parts::png::Png;
use img_parts::webp::WebP;
use img_parts::ImageEXIF;
use std::fs::{self, File};
use std::io::{BufReader, Cursor, Write};
use std::path::Path;
use tauri::AppHandle;
use tokio_util::sync::CancellationToken;

use crate::downloader::ffmpeg_exe_path;
use crate::modules::{emit_job_progress, file_name_of, file_size, BatchTracker};
use crate::paths::{
    hidden_tokio_command, run_cancellable_command, unique_output_path, TempDirGuard,
};
use crate::state::{AppState, JobResult};

pub fn apply_exif_orientation(img: DynamicImage, path: &Path) -> DynamicImage {
    let Ok(file) = File::open(path) else {
        return img;
    };
    let mut reader = BufReader::new(file);
    let Ok(exif_data) = exif::Reader::new().read_from_container(&mut reader) else {
        return img;
    };
    let Some(field) = exif_data.get_field(exif::Tag::Orientation, exif::In::PRIMARY) else {
        return img;
    };
    match field.value.get_uint(0) {
        Some(2) => img.fliph(),
        Some(3) => img.rotate180(),
        Some(4) => img.flipv(),
        Some(5) => img.rotate90().fliph(),
        Some(6) => img.rotate90(),
        Some(7) => img.rotate270().fliph(),
        Some(8) => img.rotate270(),
        _ => img,
    }
}

pub fn is_heic_path(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .as_deref(),
        Some("heic" | "heif")
    )
}

pub fn is_video_path(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .as_deref(),
        Some("mp4" | "mov" | "mkv" | "avi" | "webm" | "m4v")
    )
}

/// Loads any supported image (JPG, PNG, WebP, BMP, TIFF, AVIF, HEIC/HEIF),
/// honoring EXIF orientation and falling back to FFmpeg for HEIC/HEIF or exotic codecs.
pub async fn load_image_any(
    path: &Path,
    state: &AppState,
    cancel: &CancellationToken,
) -> Result<DynamicImage, String> {
    if !path.is_file() {
        return Err("Файл не найден".to_string());
    }

    if is_heic_path(path) {
        return decode_via_ffmpeg(path, state, cancel).await;
    }

    let path_clone = path.to_path_buf();
    let native_res = tokio::task::spawn_blocking(move || -> Result<DynamicImage, String> {
        let reader = ImageReader::open(&path_clone)
            .map_err(|e| format!("Не удалось открыть изображение: {e}"))?
            .with_guessed_format()
            .map_err(|e| format!("Не удалось определить формат изображения: {e}"))?;
        let decoded = reader
            .decode()
            .map_err(|e| format!("Повреждённое или неподдерживаемое изображение: {e}"))?;
        Ok(apply_exif_orientation(decoded, &path_clone))
    })
    .await
    .map_err(|e| format!("Ошибка потока декодирования: {e}"))?;

    match native_res {
        Ok(img) => Ok(img),
        Err(err) => {
            // Fallback to ffmpeg (e.g. AVIF without dav1d or rare variants) if installed
            if ffmpeg_exe_path().is_file() {
                decode_via_ffmpeg(path, state, cancel)
                    .await
                    .map_err(|_| err)
            } else {
                Err(err)
            }
        }
    }
}

async fn decode_via_ffmpeg(
    path: &Path,
    state: &AppState,
    cancel: &CancellationToken,
) -> Result<DynamicImage, String> {
    let ffmpeg = ffmpeg_exe_path();
    if !ffmpeg.is_file() {
        return Err("Для декодирования HEIC/AVIF требуется движок FFmpeg".to_string());
    }
    let tmp = TempDirGuard::new("heic_decode")?;
    let tmp_png = tmp.path.join("decoded.png");

    let mut cmd = hidden_tokio_command(&ffmpeg);
    cmd.arg("-y")
        .arg("-i")
        .arg(path)
        .arg("-frames:v")
        .arg("1")
        .arg(&tmp_png);

    let (code, _, stderr) = run_cancellable_command(cmd, state, cancel).await?;
    if code != 0 || !tmp_png.is_file() {
        let snippet = stderr.lines().last().unwrap_or("ошибка декодирования");
        return Err(format!("FFmpeg не смог прочитать файл: {snippet}"));
    }

    tokio::task::spawn_blocking(move || {
        image::open(&tmp_png).map_err(|e| format!("Ошибка чтения декодированного PNG: {e}"))
    })
    .await
    .map_err(|e| format!("Ошибка потока: {e}"))?
}

pub fn composite_onto_white(img: &DynamicImage) -> image::RgbImage {
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut rgb = image::RgbImage::new(w, h);
    for (x, y, px) in rgba.enumerate_pixels() {
        let [r, g, b, a] = px.0;
        let alpha = a as f32 / 255.0;
        let inv = 1.0 - alpha;
        let rr = (r as f32 * alpha + 255.0 * inv).round().clamp(0.0, 255.0) as u8;
        let gg = (g as f32 * alpha + 255.0 * inv).round().clamp(0.0, 255.0) as u8;
        let bb = (b as f32 * alpha + 255.0 * inv).round().clamp(0.0, 255.0) as u8;
        rgb.put_pixel(x, y, image::Rgb([rr, gg, bb]));
    }
    rgb
}

pub fn encode_image_to_file(
    img: &DynamicImage,
    out_path: &Path,
    format: &str,
    quality: u8,
) -> Result<(), String> {
    let q = quality.clamp(1, 100);
    let file = File::create(out_path)
        .map_err(|e| format!("Не удалось создать выходной файл: {e}"))?;

    match format.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" => {
            let rgb = composite_onto_white(img);
            let mut encoder = JpegEncoder::new_with_quality(file, q);
            encoder
                .encode(&rgb, rgb.width(), rgb.height(), ColorType::Rgb8.into())
                .map_err(|e| format!("Ошибка кодирования JPG: {e}"))
        }
        "png" => {
            let rgba = img.to_rgba8();
            let encoder = PngEncoder::new(file);
            encoder
                .write_image(&rgba, rgba.width(), rgba.height(), ColorType::Rgba8.into())
                .map_err(|e| format!("Ошибка кодирования PNG: {e}"))
        }
        "webp" => {
            // Note: image crate's WebPEncoder::new_lossless encodes lossless; for quality < 100
            // check if ffmpeg is available for lossy WebP, otherwise pure Rust lossless WebP
            let rgba = img.to_rgba8();
            let encoder = WebPEncoder::new_lossless(file);
            encoder
                .write_image(&rgba, rgba.width(), rgba.height(), ColorType::Rgba8.into())
                .map_err(|e| format!("Ошибка кодирования WebP: {e}"))
        }
        other => Err(format!("Неподдерживаемый целевой формат: {other}")),
    }
}

pub async fn run_convert_images(
    app: &AppHandle,
    state: &AppState,
    paths: Vec<String>,
    format: String,
    quality: u8,
    max_dim: Option<u32>,
    custom_output_dir: Option<String>,
) -> Result<JobResult, String> {
    let cancel = state.start_new_job_token();
    let total = paths.len();
    let mut tracker = BatchTracker::new(total);
    let target_ext = match format.to_ascii_lowercase().as_str() {
        "jpeg" | "jpg" => "jpg",
        "png" => "png",
        "webp" => "webp",
        other => {
            state.clear_job_token();
            return Err(format!("Неподдерживаемый формат: {other}"));
        }
    };

    for (idx, raw_path) in paths.iter().enumerate() {
        if cancel.is_cancelled() {
            tracker.cancelled = true;
            break;
        }
        let src = Path::new(raw_path);
        let name = file_name_of(src);
        emit_job_progress(app, idx, total, &name, Some("converting"));

        let in_bytes = file_size(src);
        let src_ext = src
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        let suffix = if src_ext == target_ext {
            "_converted"
        } else {
            ""
        };

        let out_path = match unique_output_path(
            src,
            suffix,
            Some(target_ext),
            custom_output_dir.as_deref(),
        ) {
            Ok(p) => p,
            Err(e) => {
                tracker.record_skip(src, e);
                continue;
            }
        };

        // For lossy WebP with quality < 100 when ffmpeg is available and no resize/orientation needed,
        // ffmpeg gives direct lossy WebP compression; otherwise decode + orient + resize first.
        let needs_resize = max_dim.is_some_and(|d| d > 0);
        let used_ffmpeg_webp = if target_ext == "webp"
            && quality < 100
            && !needs_resize
            && !has_non_default_orientation(src)
            && ffmpeg_exe_path().is_file()
        {
            let mut cmd = hidden_tokio_command(&ffmpeg_exe_path());
            cmd.arg("-y")
                .arg("-i")
                .arg(src)
                .arg("-frames:v")
                .arg("1")
                .arg("-q:v")
                .arg(quality.clamp(1, 100).to_string())
                .arg(&out_path);
            match run_cancellable_command(cmd, state, &cancel).await {
                Ok((0, _, _)) if out_path.is_file() => true,
                _ => {
                    let _ = fs::remove_file(&out_path);
                    false
                }
            }
        } else {
            false
        };

        if used_ffmpeg_webp {
            tracker.record_success(in_bytes, &out_path);
            emit_job_progress(app, idx + 1, total, &name, Some("converting"));
            continue;
        }

        match load_image_any(src, state, &cancel).await {
            Ok(mut img) => {
                if let Some(limit) = max_dim.filter(|&d| d > 0) {
                    let (w, h) = (img.width(), img.height());
                    if w > limit || h > limit {
                        img = img.resize(limit, limit, image::imageops::FilterType::Lanczos3);
                    }
                }

                // If target is lossy WebP and ffmpeg is available, encode via temp PNG for real lossy WebP
                let mut encoded_via_ffmpeg = false;
                if target_ext == "webp" && quality < 100 && ffmpeg_exe_path().is_file() {
                    if let Ok(tmp) = TempDirGuard::new("webp_enc") {
                        let tmp_png = tmp.path.join("src.png");
                        let img_for_png = img.clone();
                        let tp = tmp_png.clone();
                        if tokio::task::spawn_blocking(move || encode_image_to_file(&img_for_png, &tp, "png", 100))
                            .await
                            .is_ok_and(|r| r.is_ok())
                        {
                            let mut cmd = hidden_tokio_command(&ffmpeg_exe_path());
                            cmd.arg("-y")
                                .arg("-i")
                                .arg(&tmp_png)
                                .arg("-q:v")
                                .arg(quality.clamp(1, 100).to_string())
                                .arg(&out_path);
                            if let Ok((0, _, _)) = run_cancellable_command(cmd, state, &cancel).await {
                                if out_path.is_file() {
                                    encoded_via_ffmpeg = true;
                                }
                            }
                        }
                    }
                }

                if encoded_via_ffmpeg {
                    tracker.record_success(in_bytes, &out_path);
                    emit_job_progress(app, idx + 1, total, &name, Some("converting"));
                    continue;
                }

                let op = out_path.clone();
                let fmt = target_ext.to_string();
                let res = tokio::task::spawn_blocking(move || encode_image_to_file(&img, &op, &fmt, quality))
                    .await
                    .map_err(|e| format!("Ошибка потока: {e}"))
                    .and_then(|r| r);
                match res {
                    Ok(()) => tracker.record_success(in_bytes, &out_path),
                    Err(e) => {
                        let _ = fs::remove_file(&out_path);
                        tracker.record_skip(src, e);
                    }
                }
            }
            Err(e) => {
                if cancel.is_cancelled() {
                    tracker.cancelled = true;
                    break;
                }
                tracker.record_skip(src, e);
            }
        }
        emit_job_progress(app, idx + 1, total, &name, Some("converting"));
    }

    state.clear_job_token();
    Ok(tracker.finish(state))
}

fn strip_jpeg_metadata_lossless(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    let mut jpeg = Jpeg::from_bytes(bytes.into()).map_err(|e| format!("Некорректный JPEG: {e}"))?;
    jpeg.set_exif(None);
    // Also remove APP1..APP15 metadata/XMP/IPTC/Comment segments except JFIF (APP0 = 0xE0) and Adobe/ICC if needed;
    // keep SOS/DQT/DHT/SOF/APP0 so pixels are 100% intact with zero recompression.
    jpeg.segments_mut().retain(|seg| {
        let m = seg.marker();
        // Keep JFIF APP0 (0xE0), drop EXIF/XMP APP1 (0xE1), IPTC APP13 (0xED), comments COM (0xFE), APP12 (0xEC)
        !matches!(m, 0xE1 | 0xEC | 0xED | 0xFE)
    });
    let mut out = Cursor::new(Vec::new());
    jpeg.encoder()
        .write_to(&mut out)
        .map_err(|e| format!("Ошибка сохранения JPEG без EXIF: {e}"))?;
    Ok(out.into_inner())
}

fn strip_png_metadata_lossless(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    let mut png = Png::from_bytes(bytes.into()).map_err(|e| format!("Некорректный PNG: {e}"))?;
    png.set_exif(None);
    png.chunks_mut().retain(|c| {
        let kind = c.kind();
        &kind != b"tEXt" && &kind != b"zTXt" && &kind != b"iTXt" && &kind != b"eXIf" && &kind != b"tIME"
    });
    let mut out = Cursor::new(Vec::new());
    png.encoder()
        .write_to(&mut out)
        .map_err(|e| format!("Ошибка сохранения PNG без метаданных: {e}"))?;
    Ok(out.into_inner())
}

fn strip_webp_metadata_lossless(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    let mut webp = WebP::from_bytes(bytes.into()).map_err(|e| format!("Некорректный WebP: {e}"))?;
    webp.set_exif(None);
    webp.chunks_mut().retain(|c| {
        let id = c.id();
        &id != b"EXIF" && &id != b"XMP "
    });
    let mut out = Cursor::new(Vec::new());
    webp.encoder()
        .write_to(&mut out)
        .map_err(|e| format!("Ошибка сохранения WebP без EXIF: {e}"))?;
    Ok(out.into_inner())
}

fn has_non_default_orientation(path: &Path) -> bool {
    let Ok(file) = File::open(path) else {
        return false;
    };
    let mut reader = BufReader::new(file);
    let Ok(exif_data) = exif::Reader::new().read_from_container(&mut reader) else {
        return false;
    };
    exif_data
        .get_field(exif::Tag::Orientation, exif::In::PRIMARY)
        .and_then(|f| f.value.get_uint(0))
        .is_some_and(|v| v != 1)
}

pub async fn run_strip_exif(
    app: &AppHandle,
    state: &AppState,
    paths: Vec<String>,
    custom_output_dir: Option<String>,
) -> Result<JobResult, String> {
    let cancel = state.start_new_job_token();
    let total = paths.len();
    let mut tracker = BatchTracker::new(total);

    for (idx, raw_path) in paths.iter().enumerate() {
        if cancel.is_cancelled() {
            tracker.cancelled = true;
            break;
        }
        let src = Path::new(raw_path);
        let name = file_name_of(src);
        emit_job_progress(app, idx, total, &name, Some("stripping"));

        let in_bytes = file_size(src);
        let ext = src
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();

        if is_video_path(src) {
            let ffmpeg = ffmpeg_exe_path();
            if !ffmpeg.is_file() {
                tracker.record_skip(src, "Для очистки метаданных видео требуется FFmpeg".to_string());
                continue;
            }
            let out_path = match unique_output_path(src, "_clean", None, custom_output_dir.as_deref()) {
                Ok(p) => p,
                Err(e) => {
                    tracker.record_skip(src, e);
                    continue;
                }
            };
            let mut cmd = hidden_tokio_command(&ffmpeg);
            cmd.arg("-y")
                .arg("-i")
                .arg(src)
                .arg("-map")
                .arg("0")
                .arg("-map_metadata")
                .arg("-1")
                .arg("-fflags")
                .arg("+bitexact")
                .arg("-c")
                .arg("copy")
                .arg(&out_path);

            match run_cancellable_command(cmd, state, &cancel).await {
                Ok((0, _, _)) if out_path.is_file() => tracker.record_success(in_bytes, &out_path),
                Ok((_, _, stderr)) => {
                    let _ = fs::remove_file(&out_path);
                    let msg = stderr.lines().last().unwrap_or("ошибка очистки метаданных");
                    tracker.record_skip(src, format!("Не удалось очистить видео: {msg}"));
                }
                Err(e) => {
                    let _ = fs::remove_file(&out_path);
                    if cancel.is_cancelled() {
                        tracker.cancelled = true;
                        break;
                    }
                    tracker.record_skip(src, e);
                }
            }
            emit_job_progress(app, idx + 1, total, &name, Some("stripping"));
            continue;
        }

        // Image path
        if is_heic_path(src) {
            // Convert HEIC to clean JPG without EXIF (since JPEG container is universally supported)
            let out_path = match unique_output_path(src, "_clean", Some("jpg"), custom_output_dir.as_deref()) {
                Ok(p) => p,
                Err(e) => {
                    tracker.record_skip(src, e);
                    continue;
                }
            };
            match load_image_any(src, state, &cancel).await {
                Ok(img) => {
                    let op = out_path.clone();
                    match tokio::task::spawn_blocking(move || encode_image_to_file(&img, &op, "jpg", 95))
                        .await
                        .map_err(|e| format!("{e}"))
                        .and_then(|r| r)
                    {
                        Ok(()) => tracker.record_success(in_bytes, &out_path),
                        Err(e) => {
                            let _ = fs::remove_file(&out_path);
                            tracker.record_skip(src, e);
                        }
                    }
                }
                Err(e) => tracker.record_skip(src, e),
            }
            emit_job_progress(app, idx + 1, total, &name, Some("stripping"));
            continue;
        }

        let out_ext: Option<&str> = match ext.as_str() {
            "jpg" | "jpeg" | "png" | "webp" => None,
            _ => Some("png"),
        };

        let out_path = match unique_output_path(src, "_clean", out_ext, custom_output_dir.as_deref()) {
            Ok(p) => p,
            Err(e) => {
                tracker.record_skip(src, e);
                continue;
            }
        };

        let src_buf = src.to_path_buf();
        let out_buf = out_path.clone();
        let ext_clone = ext.clone();
        let strip_res = tokio::task::spawn_blocking(move || -> Result<(), String> {
            let bytes = fs::read(&src_buf)
                .map_err(|e| format!("Не удалось прочитать файл: {e}"))?;

            // If image relies on EXIF Orientation != 1, bake the rotation first so photo stays upright
            if matches!(ext_clone.as_str(), "jpg" | "jpeg") && !has_non_default_orientation(&src_buf) {
                let cleaned = strip_jpeg_metadata_lossless(bytes)?;
                let mut f = File::create(&out_buf).map_err(|e| format!("Ошибка записи: {e}"))?;
                f.write_all(&cleaned).map_err(|e| format!("Ошибка записи: {e}"))?;
                return Ok(());
            }
            if ext_clone == "png" {
                let cleaned = strip_png_metadata_lossless(bytes)?;
                let mut f = File::create(&out_buf).map_err(|e| format!("Ошибка записи: {e}"))?;
                f.write_all(&cleaned).map_err(|e| format!("Ошибка записи: {e}"))?;
                return Ok(());
            }
            if ext_clone == "webp" {
                let cleaned = strip_webp_metadata_lossless(bytes)?;
                let mut f = File::create(&out_buf).map_err(|e| format!("Ошибка записи: {e}"))?;
                f.write_all(&cleaned).map_err(|e| format!("Ошибка записи: {e}"))?;
                return Ok(());
            }

            // Fallback (rotated JPEG / BMP / TIFF / AVIF): decode with orientation applied and re-encode without metadata
            let decoded = ImageReader::new(Cursor::new(&bytes))
                .with_guessed_format()
                .map_err(|e| format!("Ошибка формата: {e}"))?
                .decode()
                .map_err(|e| format!("Повреждённое изображение: {e}"))?;
            let oriented = apply_exif_orientation(decoded, &src_buf);
            let target_fmt = match ext_clone.as_str() {
                "jpg" | "jpeg" => "jpg",
                "webp" => "webp",
                _ => "png",
            };
            encode_image_to_file(&oriented, &out_buf, target_fmt, 96)
        })
        .await
        .map_err(|e| format!("Ошибка потока: {e}"))
        .and_then(|r| r);

        match strip_res {
            Ok(()) => tracker.record_success(in_bytes, &out_path),
            Err(e) => {
                let _ = fs::remove_file(&out_path);
                tracker.record_skip(src, e);
            }
        }
        emit_job_progress(app, idx + 1, total, &name, Some("stripping"));
    }

    state.clear_job_token();
    Ok(tracker.finish(state))
}

pub async fn run_create_zip(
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

    let first = Path::new(&paths[0]);
    let out_path = match unique_output_path(first, "_archive", Some("zip"), custom_output_dir.as_deref()) {
        Ok(p) => p,
        Err(e) => {
            state.clear_job_token();
            return Err(e);
        }
    };

    let out_clone = out_path.clone();
    let app_clone = app.clone();
    let cancel_clone = cancel.clone();

    struct ZipOutcome {
        in_bytes: u64,
        skipped: Vec<(String, String)>,
        cancelled: bool,
    }

    let zip_res = tokio::task::spawn_blocking(move || -> Result<ZipOutcome, String> {
        let file = File::create(&out_clone).map_err(|e| format!("Не удалось создать ZIP: {e}"))?;
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .compression_level(Some(6));

        let mut total_in = 0u64;
        let mut skipped = Vec::new();
        let mut used_names = std::collections::HashSet::<String>::new();
        let mut cancelled = false;

        for (idx, raw) in paths.iter().enumerate() {
            if cancel_clone.is_cancelled() {
                cancelled = true;
                break;
            }
            let src = Path::new(raw);
            let base_name = file_name_of(src);
            emit_job_progress(&app_clone, idx, total, &base_name, Some("zipping"));

            if !src.is_file() {
                skipped.push((raw.clone(), "Файл не найден".to_string()));
                continue;
            }

            let entry_name = if used_names.insert(base_name.clone()) {
                base_name.clone()
            } else {
                let stem = src.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
                let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("");
                let mut candidate = base_name.clone();
                for n in 1..1000 {
                    candidate = if ext.is_empty() {
                        format!("{stem}_{n}")
                    } else {
                        format!("{stem}_{n}.{ext}")
                    };
                    if used_names.insert(candidate.clone()) {
                        break;
                    }
                }
                candidate
            };

            let sz = file_size(src);
            match File::open(src) {
                Ok(mut f) => {
                    if let Err(e) = zip.start_file(&entry_name, options) {
                        skipped.push((raw.clone(), format!("Ошибка записи в ZIP: {e}")));
                        continue;
                    }
                    if let Err(e) = std::io::copy(&mut f, &mut zip) {
                        skipped.push((raw.clone(), format!("Ошибка копирования в ZIP: {e}")));
                        continue;
                    }
                    total_in = total_in.saturating_add(sz);
                }
                Err(e) => skipped.push((raw.clone(), format!("Не удалось открыть файл: {e}"))),
            }
            emit_job_progress(&app_clone, idx + 1, total, &base_name, Some("zipping"));
        }

        if cancelled {
            return Ok(ZipOutcome {
                in_bytes: 0,
                skipped,
                cancelled: true,
            });
        }

        zip.finish().map_err(|e| format!("Ошибка финализации ZIP: {e}"))?;
        Ok(ZipOutcome {
            in_bytes: total_in,
            skipped,
            cancelled: false,
        })
    })
    .await
    .map_err(|e| format!("Ошибка потока архивации: {e}"))?;

    match zip_res {
        Ok(ZipOutcome {
            in_bytes,
            skipped,
            cancelled,
        }) => {
            for (p, reason) in skipped {
                tracker.record_skip(Path::new(&p), reason);
            }
            if cancelled {
                let _ = fs::remove_file(&out_path);
                tracker.cancelled = true;
            } else if in_bytes > 0 {
                tracker.record_success(in_bytes, &out_path);
            } else {
                let _ = fs::remove_file(&out_path);
            }
        }
        Err(e) => {
            let _ = fs::remove_file(&out_path);
            state.clear_job_token();
            return Err(e);
        }
    }

    state.clear_job_token();
    Ok(tracker.finish(state))
}

#[allow(dead_code)]
fn _blank_rgba(w: u32, h: u32) -> RgbaImage {
    RgbaImage::from_pixel(w, h, Rgba([255, 255, 255, 255]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_jpeg_exif_removes_app1_segment() {
        let img = DynamicImage::ImageRgb8(image::RgbImage::from_pixel(16, 16, image::Rgb([12, 34, 56])));
        let mut buf = Vec::new();
        JpegEncoder::new_with_quality(&mut buf, 90)
            .encode(img.as_bytes(), 16, 16, ColorType::Rgb8.into())
            .unwrap();

        let mut jpeg = Jpeg::from_bytes(buf.into()).unwrap();
        jpeg.set_exif(Some(vec![1, 2, 3, 4, 5].into()));
        let mut with_exif = Vec::new();
        jpeg.encoder().write_to(&mut with_exif).unwrap();

        let cleaned = strip_jpeg_metadata_lossless(with_exif).unwrap();
        let reparsed = Jpeg::from_bytes(cleaned.into()).unwrap();
        assert!(reparsed.exif().is_none());
    }
}
