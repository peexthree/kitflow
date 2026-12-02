use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::imageops::FilterType;
use image::{ColorType, DynamicImage, GenericImageView, ImageBuffer, ImageEncoder, Luma, Rgb, Rgba, RgbaImage};
use ndarray::Array4;
use ort::environment::Environment;
use ort::ep::DirectML;
use ort::session::Session;
use ort::value::TensorRef;
use std::fs::{self, File};
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use tauri::AppHandle;

use crate::downloader::{onnx_dll_path, onnx_model_path};
use crate::modules::converter::load_image_any;
use crate::modules::{emit_job_progress, file_name_of, file_size, BatchTracker};
use crate::paths::unique_output_path;
use crate::state::{AppState, JobResult};

static ORT_ENV: OnceLock<Mutex<Option<(Environment, bool)>>> = OnceLock::new();
static ISNET_SESSION: OnceLock<Mutex<Option<(Session, bool)>>> = OnceLock::new();

fn get_or_init_env(use_directml: bool) -> Result<Environment, String> {
    let lock = ORT_ENV.get_or_init(|| Mutex::new(None));
    let mut guard = lock
        .lock()
        .map_err(|_| "Не удалось захватить блокировку ONNX Runtime".to_string())?;

    if let Some((ref env, prev_dml)) = *guard {
        if prev_dml == use_directml {
            return Ok(env.clone());
        }
    }

    let dll_path = onnx_dll_path();
    if !dll_path.is_file() {
        return Err("Библиотека onnxruntime.dll не найдена".to_string());
    }

    let builder = ort::init_from(&dll_path)
        .map_err(|e| format!("Не удалось загрузить onnxruntime.dll: {e}"))?;

    let env = if use_directml {
        match builder
            .with_execution_providers([DirectML::default().build()])
            .build()
        {
            Ok(e) => e,
            Err(_) => ort::init_from(&dll_path)
                .map_err(|e| format!("Ошибка инициализации CPU ONNX Runtime: {e}"))?
                .build()
                .map_err(|e| format!("Ошибка построения среды ONNX Runtime: {e}"))?,
        }
    } else {
        builder
            .build()
            .map_err(|e| format!("Ошибка инициализации ONNX Runtime: {e}"))?
    };

    *guard = Some((env.clone(), use_directml));
    Ok(env)
}

fn create_isnet_session(use_directml: bool) -> Result<Session, String> {
    let model = onnx_model_path();
    if !model.is_file() {
        return Err("ИИ-модель isnet-general-use.onnx не загружена".to_string());
    }
    let env = get_or_init_env(use_directml)?;

    match Session::builder(&env)
        .and_then(|mut b| b.commit_from_file(&model))
    {
        Ok(session) => Ok(session),
        Err(err) if use_directml => {
            // Clean fallback to pure CPU if DirectML provider fails on unsupported GPU
            let cpu_env = get_or_init_env(false)?;
            Session::builder(&cpu_env)
                .and_then(|mut b| b.commit_from_file(&model))
                .map_err(|_| format!("Ошибка загрузки IS-Net модели: {err}"))
        }
        Err(err) => Err(format!("Ошибка загрузки IS-Net модели: {err}")),
    }
}

fn infer_alpha_mask(session: &mut Session, img: &DynamicImage) -> Result<ImageBuffer<Luma<u8>, Vec<u8>>, String> {
    let (orig_w, orig_h) = img.dimensions();
    let resized = img.resize_exact(1024, 1024, FilterType::Lanczos3).to_rgb8();

    let max_val = resized
        .as_raw()
        .iter()
        .copied()
        .max()
        .unwrap_or(255)
        .max(1) as f32;

    let mut input = Array4::<f32>::zeros((1, 3, 1024, 1024));
    for (x, y, px) in resized.enumerate_pixels() {
        let r = px.0[0] as f32 / max_val;
        let g = px.0[1] as f32 / max_val;
        let b = px.0[2] as f32 / max_val;
        input[[0, 0, y as usize, x as usize]] = r - 0.5;
        input[[0, 1, y as usize, x as usize]] = g - 0.5;
        input[[0, 2, y as usize, x as usize]] = b - 0.5;
    }

    let input_name = session
        .inputs()
        .first()
        .map(|i| i.name().to_string())
        .unwrap_or_else(|| "input_image".to_string());

    let tensor = TensorRef::from_array_view(input.view())
        .map_err(|e| format!("Ошибка подготовки тензора ONNX: {e}"))?;
    let outputs = session
        .run(ort::inputs![input_name.as_str() => tensor])
        .map_err(|e| format!("Ошибка инференса IS-Net: {e}"))?;

    let (_, output_val) = outputs
        .iter()
        .next()
        .ok_or_else(|| "Модель не вернула выходной тензор".to_string())?;
    let pred_view = output_val
        .try_extract_array::<f32>()
        .map_err(|e| format!("Ошибка извлечения маски из тензора: {e}"))?;

    let mut min_v = f32::INFINITY;
    let mut max_v = f32::NEG_INFINITY;
    for &v in pred_view.iter() {
        if v.is_finite() {
            if v < min_v {
                min_v = v;
            }
            if v > max_v {
                max_v = v;
            }
        }
    }
    let span = (max_v - min_v).max(1e-6);

    let mut mask_1024 = ImageBuffer::<Luma<u8>, Vec<u8>>::new(1024, 1024);
    let raw_slice: Vec<f32> = pred_view.iter().copied().take(1024 * 1024).collect();
    if raw_slice.len() < 1024 * 1024 {
        return Err("Неожиданный размер выходной маски модели".to_string());
    }
    for y in 0..1024u32 {
        for x in 0..1024u32 {
            let v = raw_slice[(y * 1024 + x) as usize];
            let norm = ((v - min_v) / span).clamp(0.0, 1.0);
            mask_1024.put_pixel(x, y, Luma([(norm * 255.0).round() as u8]));
        }
    }

    // Upscale mask back to original HD/4K resolution
    Ok(image::imageops::resize(
        &mask_1024,
        orig_w,
        orig_h,
        FilterType::Lanczos3,
    ))
}

fn apply_mask_transparent(img: &DynamicImage, mask: &ImageBuffer<Luma<u8>, Vec<u8>>) -> RgbaImage {
    let rgb = img.to_rgb8();
    let (w, h) = rgb.dimensions();
    let mut out = RgbaImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let p = rgb.get_pixel(x, y);
            let a = mask.get_pixel(x, y).0[0];
            out.put_pixel(x, y, Rgba([p.0[0], p.0[1], p.0[2], a]));
        }
    }
    out
}

fn apply_mask_white_padded(
    img: &DynamicImage,
    mask: &ImageBuffer<Luma<u8>, Vec<u8>>,
) -> image::RgbImage {
    let rgba = apply_mask_transparent(img, mask);
    let (w, h) = rgba.dimensions();

    // Find tight foreground bounds (alpha > 20) to gently center/pad product/document photos
    let mut min_x = w;
    let mut min_y = h;
    let mut max_x = 0u32;
    let mut max_y = 0u32;
    let mut found = false;

    for y in 0..h {
        for x in 0..w {
            if rgba.get_pixel(x, y).0[3] > 20 {
                found = true;
                if x < min_x { min_x = x; }
                if y < min_y { min_y = y; }
                if x > max_x { max_x = x; }
                if y > max_y { max_y = y; }
            }
        }
    }

    let mut out = image::RgbImage::from_pixel(w, h, Rgb([255, 255, 255]));
    if !found {
        return out;
    }

    let obj_w = (max_x - min_x + 1) as f32;
    let obj_h = (max_y - min_y + 1) as f32;
    let pad_ratio = 0.06_f32;
    let avail_w = w as f32 * (1.0 - pad_ratio * 2.0);
    let avail_h = h as f32 * (1.0 - pad_ratio * 2.0);
    let scale = (avail_w / obj_w).min(avail_h / obj_h).min(1.0);

    let crop = image::imageops::crop_imm(&rgba, min_x, min_y, obj_w as u32, obj_h as u32).to_image();
    let dst_w = ((obj_w * scale).round() as u32).max(1).min(w);
    let dst_h = ((obj_h * scale).round() as u32).max(1).min(h);
    let placed = if dst_w != obj_w as u32 || dst_h != obj_h as u32 {
        image::imageops::resize(&crop, dst_w, dst_h, FilterType::Lanczos3)
    } else {
        crop
    };

    let offset_x = (w - dst_w) / 2;
    let offset_y = (h - dst_h) / 2;

    for y in 0..dst_h {
        for x in 0..dst_w {
            let px = placed.get_pixel(x, y);
            let a = px.0[3] as f32 / 255.0;
            let inv = 1.0 - a;
            let r = (px.0[0] as f32 * a + 255.0 * inv).round().clamp(0.0, 255.0) as u8;
            let g = (px.0[1] as f32 * a + 255.0 * inv).round().clamp(0.0, 255.0) as u8;
            let b = (px.0[2] as f32 * a + 255.0 * inv).round().clamp(0.0, 255.0) as u8;
            out.put_pixel(offset_x + x, offset_y + y, Rgb([r, g, b]));
        }
    }

    out
}

pub async fn run_bg_remove(
    app: &AppHandle,
    state: &AppState,
    paths: Vec<String>,
    white_bg: bool,
    custom_output_dir: Option<String>,
) -> Result<JobResult, String> {
    let cancel = state.start_new_job_token();
    let use_directml = state
        .settings
        .lock()
        .map(|s| s.use_direct_ml)
        .unwrap_or(true);

    let total = paths.len();
    let mut tracker = BatchTracker::new(total);

    if let Some(first) = paths.first() {
        emit_job_progress(app, 0, total, &file_name_of(Path::new(first)), Some("loading_model"));
    }

    let mut session = match tokio::task::spawn_blocking(move || {
        let lock = ISNET_SESSION.get_or_init(|| Mutex::new(None));
        if let Ok(mut guard) = lock.lock() {
            if let Some((sess, prev_dml)) = guard.take() {
                if prev_dml == use_directml {
                    return Ok(sess);
                }
            }
        }
        create_isnet_session(use_directml)
    })
    .await
    {
        Ok(Ok(s)) => s,
        Ok(Err(e)) => {
            state.clear_job_token();
            return Err(e);
        }
        Err(e) => {
            state.clear_job_token();
            return Err(format!("Ошибка запуска потока ONNX: {e}"));
        }
    };

    if cancel.is_cancelled() {
        if let Ok(mut guard) = ISNET_SESSION.get_or_init(|| Mutex::new(None)).lock() {
            *guard = Some((session, use_directml));
        }
        tracker.cancelled = true;
        state.clear_job_token();
        return Ok(tracker.finish(state));
    }

    for (idx, raw) in paths.iter().enumerate() {
        if cancel.is_cancelled() {
            tracker.cancelled = true;
            break;
        }
        let src = Path::new(raw);
        let name = file_name_of(src);
        emit_job_progress(app, idx, total, &name, Some("bg_remove"));
        let in_bytes = file_size(src);

        let img = match load_image_any(src, state, &cancel).await {
            Ok(im) => im,
            Err(e) => {
                if cancel.is_cancelled() {
                    tracker.cancelled = true;
                    break;
                }
                tracker.record_skip(src, e);
                continue;
            }
        };

        let (suffix, ext) = if white_bg {
            ("_white", "jpg")
        } else {
            ("_nobg", "png")
        };

        let out_path = match unique_output_path(src, suffix, Some(ext), custom_output_dir.as_deref()) {
            Ok(p) => p,
            Err(e) => {
                tracker.record_skip(src, e);
                continue;
            }
        };

        let out_clone = out_path.clone();
        let (sess_back, res) = match tokio::task::spawn_blocking(move || {
            let outcome: Result<(), String> = (|| {
                let mask = infer_alpha_mask(&mut session, &img)?;
                let file = File::create(&out_clone)
                    .map_err(|e| format!("Не удалось создать файл: {e}"))?;
                if white_bg {
                    let rgb = apply_mask_white_padded(&img, &mask);
                    let mut enc = JpegEncoder::new_with_quality(file, 92);
                    enc.encode(&rgb, rgb.width(), rgb.height(), ColorType::Rgb8.into())
                        .map_err(|e| format!("Ошибка записи JPG: {e}"))?;
                } else {
                    let rgba = apply_mask_transparent(&img, &mask);
                    let enc = PngEncoder::new(file);
                    enc.write_image(&rgba, rgba.width(), rgba.height(), ColorType::Rgba8.into())
                        .map_err(|e| format!("Ошибка записи PNG: {e}"))?;
                }
                Ok(())
            })();
            (session, outcome)
        })
        .await
        {
            Ok(pair) => pair,
            Err(e) => {
                state.clear_job_token();
                return Err(format!("Ошибка потока инференса: {e}"));
            }
        };

        session = sess_back;

        match res {
            Ok(()) => tracker.record_success(in_bytes, &out_path),
            Err(e) => {
                let _ = fs::remove_file(&out_path);
                tracker.record_skip(src, e);
            }
        }
        emit_job_progress(app, idx + 1, total, &name, Some("bg_remove"));
    }

    if let Ok(mut guard) = ISNET_SESSION.get_or_init(|| Mutex::new(None)).lock() {
        *guard = Some((session, use_directml));
    }

    state.clear_job_token();
    Ok(tracker.finish(state))
}
