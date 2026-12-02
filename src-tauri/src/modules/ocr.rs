use image::codecs::png::{CompressionType, FilterType as PngFilterType, PngEncoder};
use image::{ColorType, DynamicImage, ImageEncoder};
use serde::Serialize;
use std::path::Path;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder};

use crate::modules::converter::load_image_any;
use crate::state::{AppState, CapturedScreen};

#[cfg(windows)]
use windows::{
    core::HSTRING,
    Globalization::Language,
    Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap},
    Media::Ocr::OcrEngine,
    Storage::Streams::DataWriter,
    Win32::Foundation::{HWND, POINT},
    Win32::UI::WindowsAndMessaging::{
        GetCursorPos, SetWindowDisplayAffinity, WINDOW_DISPLAY_AFFINITY,
    },
};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OcrLanguageInfo {
    pub tag: String,
    pub display_name: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OcrCapabilities {
    pub languages: Vec<OcrLanguageInfo>,
    pub has_russian: bool,
    pub has_english: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OcrResultPayload {
    pub text: String,
    pub language: String,
    pub copied_to_clipboard: bool,
    pub source_label: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OcrCaptureMeta {
    pub width: u32,
    pub height: u32,
    pub monitor_width: u32,
    pub monitor_height: u32,
    pub scale_factor: f64,
}

#[cfg(windows)]
pub fn get_ocr_capabilities() -> Result<OcrCapabilities, String> {
    let langs = OcrEngine::AvailableRecognizerLanguages()
        .map_err(|e| format!("Не удалось получить языковые пакеты OCR: {e}"))?;

    let mut out = Vec::new();
    let mut has_russian = false;
    let mut has_english = false;

    let count = langs.Size().unwrap_or(0);
    for i in 0..count {
        if let Ok(lang) = langs.GetAt(i) {
            let tag = lang
                .LanguageTag()
                .map(|s| s.to_string_lossy())
                .unwrap_or_default();
            let display_name = lang
                .DisplayName()
                .map(|s| s.to_string_lossy())
                .unwrap_or_else(|_| tag.clone());
            let lower = tag.to_ascii_lowercase();
            if lower.starts_with("ru") {
                has_russian = true;
            }
            if lower.starts_with("en") {
                has_english = true;
            }
            out.push(OcrLanguageInfo { tag, display_name });
        }
    }

    Ok(OcrCapabilities {
        languages: out,
        has_russian,
        has_english,
    })
}

#[cfg(not(windows))]
pub fn get_ocr_capabilities() -> Result<OcrCapabilities, String> {
    Err("Windows.Media.Ocr доступен только на Windows 10/11".to_string())
}

#[cfg(windows)]
fn recognize_rgba_winrt(
    rgba: &[u8],
    width: u32,
    height: u32,
    lang_tag: Option<&str>,
) -> Result<(String, String), String> {
    if width == 0 || height == 0 {
        return Err("Выделенная область пуста".to_string());
    }

    // Create IBuffer containing RGBA8 pixels
    let writer = DataWriter::new().map_err(|e| format!("DataWriter ошибка: {e}"))?;
    writer
        .WriteBytes(rgba)
        .map_err(|e| format!("Ошибка записи пикселей OCR: {e}"))?;
    let buffer = writer
        .DetachBuffer()
        .map_err(|e| format!("DetachBuffer ошибка: {e}"))?;

    let bitmap = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(
        &buffer,
        BitmapPixelFormat::Rgba8,
        width as i32,
        height as i32,
        BitmapAlphaMode::Straight,
    )
    .map_err(|e| format!("Ошибка создания SoftwareBitmap: {e}"))?;

    let (engine, used_lang) = if let Some(tag) = lang_tag.filter(|s| !s.trim().is_empty() && *s != "auto") {
        let lang = Language::CreateLanguage(&HSTRING::from(tag))
            .map_err(|e| format!("Неверный код языка {tag}: {e}"))?;
        let eng = OcrEngine::TryCreateFromLanguage(&lang)
            .map_err(|e| format!("Язык OCR '{tag}' не установлен в системе: {e}"))?;
        (eng, tag.to_string())
    } else {
        let eng = OcrEngine::TryCreateFromUserProfileLanguages()
            .map_err(|e| format!("Не удалось инициализировать Windows OCR: {e}"))?;
        let tag = eng
            .RecognizerLanguage()
            .and_then(|l| l.LanguageTag())
            .map(|s| s.to_string_lossy())
            .unwrap_or_else(|_| "auto".to_string());
        (eng, tag)
    };

    let result = engine
        .RecognizeAsync(&bitmap)
        .map_err(|e| format!("Ошибка запуска OCR: {e}"))?
        .join()
        .map_err(|e| format!("Ошибка распознавания текста: {e}"))?;

    let lines = result
        .Lines()
        .map_err(|e| format!("Ошибка чтения строк OCR: {e}"))?;
    let mut joined = Vec::new();
    let count = lines.Size().unwrap_or(0);
    for i in 0..count {
        if let Ok(line) = lines.GetAt(i) {
            if let Ok(text) = line.Text() {
                joined.push(text.to_string_lossy());
            }
        }
    }

    Ok((joined.join("\r\n"), used_lang))
}

#[cfg(not(windows))]
fn recognize_rgba_winrt(
    _rgba: &[u8],
    _width: u32,
    _height: u32,
    _lang_tag: Option<&str>,
) -> Result<(String, String), String> {
    Err("Windows.Media.Ocr доступен только на Windows".to_string())
}

pub async fn run_ocr_image(
    state: &AppState,
    path: String,
    lang: Option<String>,
) -> Result<String, String> {
    let cancel = state.start_new_job_token();
    let img = match load_image_any(Path::new(&path), state, &cancel).await {
        Ok(im) => im,
        Err(e) => {
            state.clear_job_token();
            return Err(e);
        }
    };

    let res = tokio::task::spawn_blocking(move || -> Result<String, String> {
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        let (text, _) = recognize_rgba_winrt(rgba.as_raw(), w, h, lang.as_deref())?;
        Ok(text)
    })
    .await
    .map_err(|e| format!("Ошибка потока OCR: {e}"))?;

    state.clear_job_token();
    res
}

#[cfg(windows)]
pub fn exclude_window_from_capture(window: &tauri::WebviewWindow) {
    // WDA_EXCLUDEFROMCAPTURE = 0x00000011 (Windows 10 2004+)
    if let Ok(hwnd) = window.hwnd() {
        unsafe {
            let _ = SetWindowDisplayAffinity(
                HWND(hwnd.0),
                WINDOW_DISPLAY_AFFINITY(0x0000_0011),
            );
        }
    }
}

#[cfg(not(windows))]
pub fn exclude_window_from_capture(_window: &tauri::WebviewWindow) {}

pub async fn start_screen_ocr(app: &AppHandle, state: &AppState) -> Result<(), String> {
    if let Some(existing) = app.get_webview_window("ocr-overlay") {
        let _ = existing.close();
        tokio::time::sleep(std::time::Duration::from_millis(60)).await;
    }

    // Run screen capture & PNG encoding off the main UI thread to prevent WebView2 deadlocks
    let capture_res = tokio::task::spawn_blocking(|| -> Result<CapturedScreen, String> {
        #[cfg(windows)]
        {
            let mut pt = POINT::default();
            unsafe {
                let _ = GetCursorPos(&mut pt);
            }
            let monitor = xcap::Monitor::from_point(pt.x, pt.y)
                .or_else(|_| {
                    xcap::Monitor::all().and_then(|mut ms| {
                        ms.pop()
                            .ok_or_else(|| xcap::XCapError::new("Монитор не найден"))
                    })
                })
                .map_err(|e| format!("Не удалось определить монитор: {e}"))?;

            let mon_x = monitor.x().unwrap_or(0);
            let mon_y = monitor.y().unwrap_or(0);
            let mon_w = monitor.width().unwrap_or(1920);
            let mon_h = monitor.height().unwrap_or(1080);
            let scale = monitor.scale_factor().unwrap_or(1.0) as f64;

            let captured = monitor
                .capture_image()
                .map_err(|e| format!("Не удалось сделать снимок экрана: {e}"))?;
            let (img_w, img_h) = captured.dimensions();

            let mut png_bytes = Vec::new();
            let encoder = PngEncoder::new_with_quality(
                &mut png_bytes,
                CompressionType::Fast,
                PngFilterType::NoFilter,
            );
            encoder
                .write_image(captured.as_raw(), img_w, img_h, ColorType::Rgba8.into())
                .map_err(|e| format!("Ошибка кодирования снимка экрана: {e}"))?;

            Ok(CapturedScreen {
                rgba: captured.into_raw(),
                png_bytes,
                width: img_w,
                height: img_h,
                monitor_x: mon_x,
                monitor_y: mon_y,
                monitor_width: mon_w,
                monitor_height: mon_h,
                scale_factor: scale,
            })
        }
        #[cfg(not(windows))]
        {
            Err("Доступно только на Windows".to_string())
        }
    })
    .await
    .map_err(|e| format!("Ошибка потока захвата экрана: {e}"))??;

    let mon_x = capture_res.monitor_x;
    let mon_y = capture_res.monitor_y;
    let img_w = capture_res.width;
    let img_h = capture_res.height;
    let scale = capture_res.scale_factor.max(1.0);

    if let Ok(mut guard) = state.ocr_capture.lock() {
        *guard = Some(capture_res);
    }

    let mut overlay_builder = WebviewWindowBuilder::new(
        app,
        "ocr-overlay",
        WebviewUrl::App("index.html?mode=ocr-overlay".into()),
    )
    .title("KITflow OCR")
    .decorations(false)
    .transparent(true)
    .always_on_top(true)
    .skip_taskbar(true)
    .resizable(false)
    .shadow(false)
    .visible(false)
    .position((mon_x as f64) / scale, (mon_y as f64) / scale)
    .inner_size((img_w as f64) / scale, (img_h as f64) / scale);

    if let Some(wv_dir) = crate::paths::portable_webview_data_dir() {
        let _ = std::fs::create_dir_all(&wv_dir);
        overlay_builder = overlay_builder.data_directory(wv_dir);
    }

    let overlay = overlay_builder
        .build()
        .map_err(|e| format!("Не удалось открыть оверлей выделения области: {e}"))?;

    // Apply exact physical coordinates so multi-DPI monitors align pixel-for-pixel
    let _ = overlay.set_position(PhysicalPosition::new(mon_x, mon_y));
    let _ = overlay.set_size(PhysicalSize::new(img_w, img_h));
    exclude_window_from_capture(&overlay);
    let _ = overlay.show();
    let _ = overlay.set_focus();
    Ok(())
}

pub async fn run_ocr_region(
    app: &AppHandle,
    state: &AppState,
    norm_x: f64,
    norm_y: f64,
    norm_w: f64,
    norm_h: f64,
    lang: Option<String>,
) -> Result<OcrResultPayload, String> {
    if let Some(overlay) = app.get_webview_window("ocr-overlay") {
        let _ = overlay.close();
    }

    let (rgba, full_w, full_h) = {
        let mut guard = state
            .ocr_capture
            .lock()
            .map_err(|_| "Ошибка доступа к снимку экрана".to_string())?;
        let cap = guard
            .take()
            .ok_or_else(|| "Снимок экрана отсутствует".to_string())?;
        (cap.rgba, cap.width, cap.height)
    };

    let crop_x = (norm_x.clamp(0.0, 1.0) * full_w as f64).round() as u32;
    let crop_y = (norm_y.clamp(0.0, 1.0) * full_h as f64).round() as u32;
    let crop_w = (norm_w.clamp(0.0, 1.0) * full_w as f64).round() as u32;
    let crop_h = (norm_h.clamp(0.0, 1.0) * full_h as f64).round() as u32;

    if crop_w < 6 || crop_h < 6 {
        return Err("Выделена слишком маленькая область".to_string());
    }

    let safe_w = crop_w.min(full_w.saturating_sub(crop_x));
    let safe_h = crop_h.min(full_h.saturating_sub(crop_y));

    let (text, used_lang, final_bytes, fw, fh) =
        tokio::task::spawn_blocking(move || -> Result<(String, String, Vec<u8>, u32, u32), String> {
            let full_img = image::RgbaImage::from_raw(full_w, full_h, rgba)
                .ok_or_else(|| "Некорректный буфер снимка экрана".to_string())?;
            let cropped =
                image::imageops::crop_imm(&full_img, crop_x, crop_y, safe_w, safe_h).to_image();
            let (cw, ch) = cropped.dimensions();
            // Upscale tiny regions 2x for noticeably sharper WinRT OCR on small UI fonts
            let final_img = if cw < 400 || ch < 120 {
                DynamicImage::ImageRgba8(cropped)
                    .resize(cw * 2, ch * 2, image::imageops::FilterType::Lanczos3)
                    .to_rgba8()
            } else {
                cropped
            };
            let (fw, fh) = final_img.dimensions();
            let raw = final_img.into_raw();
            let (text, used_lang) = recognize_rgba_winrt(&raw, fw, fh, lang.as_deref())?;
            Ok((text, used_lang, raw, fw, fh))
        })
        .await
        .map_err(|e| format!("Ошибка потока OCR: {e}"))??;

    if let Ok(mut guard) = state.last_ocr_crop.lock() {
        *guard = Some((final_bytes, fw, fh));
    }

    let copied = if !text.trim().is_empty() {
        use tauri_plugin_clipboard_manager::ClipboardExt;
        app.clipboard().write_text(&text).is_ok()
    } else {
        false
    };

    let payload = OcrResultPayload {
        text,
        language: used_lang,
        copied_to_clipboard: copied,
        source_label: "Снимок области экрана".to_string(),
    };

    let _ = app.emit("ocr-result", &payload);
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.show();
        let _ = main.unminimize();
        let _ = main.set_focus();
    }

    Ok(payload)
}

pub async fn rerun_last_screen_ocr(
    app: &AppHandle,
    state: &AppState,
    lang: Option<String>,
) -> Result<OcrResultPayload, String> {
    let (raw, fw, fh) = {
        let guard = state
            .last_ocr_crop
            .lock()
            .map_err(|_| "Ошибка доступа к снимку OCR".to_string())?;
        guard
            .clone()
            .ok_or_else(|| "Сохранённый фрагмент экрана отсутствует".to_string())?
    };

    let (text, used_lang) = tokio::task::spawn_blocking(move || {
        recognize_rgba_winrt(&raw, fw, fh, lang.as_deref())
    })
    .await
    .map_err(|e| format!("Ошибка потока OCR: {e}"))??;

    let copied = if !text.trim().is_empty() {
        use tauri_plugin_clipboard_manager::ClipboardExt;
        app.clipboard().write_text(&text).is_ok()
    } else {
        false
    };

    Ok(OcrResultPayload {
        text,
        language: used_lang,
        copied_to_clipboard: copied,
        source_label: "Снимок области экрана".to_string(),
    })
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
    use image::{Rgba, RgbaImage};

    #[test]
    fn winrt_ocr_recognizes_rendered_text() {
        let caps = match get_ocr_capabilities() {
            Ok(c) if !c.languages.is_empty() => c,
            _ => return, // Skip on headless CI runners without Windows OCR language packs
        };
        let _ = caps;

        let font_bytes = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf").unwrap();
        let font = FontRef::try_from_slice(&font_bytes).unwrap();
        let scale = PxScale::from(42.0);
        let scaled = font.as_scaled(scale);

        let mut img = RgbaImage::from_pixel(640, 140, Rgba([255, 255, 255, 255]));
        let text = "KITFLOW 2026";
        let mut x = 32.0f32;
        let baseline = 85.0f32;
        let mut prev = None;
        for ch in text.chars() {
            let gid = font.glyph_id(ch);
            if let Some(p) = prev {
                x += scaled.kern(p, gid);
            }
            let glyph = gid.with_scale_and_position(scale, ab_glyph::point(x, baseline));
            if let Some(outlined) = font.outline_glyph(glyph) {
                let bounds = outlined.px_bounds();
                outlined.draw(|gx, gy, cov| {
                    let px = bounds.min.x as i32 + gx as i32;
                    let py = bounds.min.y as i32 + gy as i32;
                    if px >= 0 && py >= 0 && (px as u32) < 640 && (py as u32) < 140 {
                        let v = (255.0 * (1.0 - cov)).round().clamp(0.0, 255.0) as u8;
                        img.put_pixel(px as u32, py as u32, Rgba([v, v, v, 255]));
                    }
                });
            }
            x += scaled.h_advance(gid);
            prev = Some(gid);
        }

        let (recognized, used_lang) =
            recognize_rgba_winrt(img.as_raw(), 640, 140, None).expect("WinRT OCR call failed");
        println!("OCR ({used_lang}): {recognized}");
        assert!(
            recognized.to_uppercase().contains("KITFLOW") || recognized.contains("2026"),
            "Unexpected OCR result: {recognized}"
        );
    }
}
