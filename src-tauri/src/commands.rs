use std::collections::HashMap;
use std::path::Path;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

use crate::downloader::{check_tools_map, download_dependency_tool};
use crate::modules::{bg_remove, converter, ocr, pdf, video};
use crate::paths::{hidden_std_command, is_portable_installation};
use crate::settings::save_settings_to_disk;
use crate::state::{AppSettings, AppState, AppStats, JobResult};
use crate::stats::save_stats;
use crate::updater::{check_github_updates, download_and_install_update, UpdateInfo};

const EMBEDDED_CHANGELOG: &str = include_str!("../../CHANGELOG.md");

fn resolve_output_dir(state: &AppState, override_dir: Option<String>) -> Option<String> {
    override_dir.or_else(|| {
        state
            .settings
            .lock()
            .ok()
            .and_then(|s| s.output_dir.clone())
    })
}

#[tauri::command]
pub fn check_dependencies(tools: Vec<String>) -> HashMap<String, bool> {
    check_tools_map(&tools)
}

#[tauri::command]
pub async fn download_dependency(
    app: AppHandle,
    state: State<'_, AppState>,
    tool: String,
) -> Result<(), String> {
    download_dependency_tool(&app, &state, &tool).await
}

#[tauri::command]
pub fn cancel_dependency_download(state: State<'_, AppState>) -> Result<(), String> {
    if let Ok(guard) = state.download_cancel_token.lock() {
        if let Some(token) = guard.as_ref() {
            token.cancel();
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn run_pdf_merge(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
    output_dir: Option<String>,
) -> Result<JobResult, String> {
    let dir = resolve_output_dir(&state, output_dir);
    pdf::run_pdf_merge(&app, &state, paths, dir).await
}

#[tauri::command]
pub async fn run_pdf_compress(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
    target_mb: f64,
) -> Result<JobResult, String> {
    let dir = resolve_output_dir(&state, None);
    pdf::run_pdf_compress(&app, &state, paths, target_mb, dir).await
}

#[tauri::command]
pub async fn run_pdf_watermark(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
    text: String,
    flatten: bool,
) -> Result<JobResult, String> {
    let dir = resolve_output_dir(&state, None);
    pdf::run_pdf_watermark(&app, &state, paths, text, flatten, dir).await
}

#[tauri::command]
pub async fn run_pdf_split(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
    as_images: bool,
) -> Result<JobResult, String> {
    let dir = resolve_output_dir(&state, None);
    pdf::run_pdf_split(&app, &state, path, as_images, dir).await
}

#[tauri::command]
pub async fn run_bg_remove(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
    white_bg: bool,
) -> Result<JobResult, String> {
    let dir = resolve_output_dir(&state, None);
    bg_remove::run_bg_remove(&app, &state, paths, white_bg, dir).await
}

#[tauri::command]
pub async fn run_video_compress(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
    target_mb: f64,
) -> Result<JobResult, String> {
    let dir = resolve_output_dir(&state, None);
    video::run_video_compress(&app, &state, paths, target_mb, dir).await
}

#[tauri::command]
pub async fn run_video_to_mp4(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
) -> Result<JobResult, String> {
    let dir = resolve_output_dir(&state, None);
    video::run_video_to_mp4(&app, &state, paths, dir).await
}

#[tauri::command]
pub async fn run_video_to_mp3(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
) -> Result<JobResult, String> {
    let dir = resolve_output_dir(&state, None);
    video::run_video_to_mp3(&app, &state, paths, dir).await
}

#[tauri::command]
pub async fn run_video_to_gif(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<JobResult, String> {
    let dir = resolve_output_dir(&state, None);
    video::run_video_to_gif(&app, &state, path, dir).await
}

#[tauri::command]
pub async fn run_convert_images(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
    format: String,
    quality: u8,
) -> Result<JobResult, String> {
    let dir = resolve_output_dir(&state, None);
    converter::run_convert_images(&app, &state, paths, format, quality, dir).await
}

#[tauri::command]
pub async fn run_strip_exif(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
) -> Result<JobResult, String> {
    let dir = resolve_output_dir(&state, None);
    converter::run_strip_exif(&app, &state, paths, dir).await
}

#[tauri::command]
pub async fn run_ocr_image(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
    lang: Option<String>,
) -> Result<String, String> {
    let text = ocr::run_ocr_image(&state, path, lang).await?;
    if !text.trim().is_empty() {
        use tauri_plugin_clipboard_manager::ClipboardExt;
        let _ = app.clipboard().write_text(&text);
    }
    Ok(text)
}

#[tauri::command]
pub fn start_screen_ocr(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    ocr::start_screen_ocr(&app, &state)
}

#[tauri::command]
pub fn get_ocr_capture_data(state: State<'_, AppState>) -> Result<(ocr::OcrCaptureMeta, String), String> {
    use base64::Engine;
    let guard = state
        .ocr_capture
        .lock()
        .map_err(|_| "Ошибка доступа к снимку экрана".to_string())?;
    let cap = guard
        .as_ref()
        .ok_or_else(|| "Снимок экрана не найден".to_string())?;
    let meta = ocr::OcrCaptureMeta {
        width: cap.width,
        height: cap.height,
        monitor_width: cap.monitor_width,
        monitor_height: cap.monitor_height,
        scale_factor: cap.scale_factor,
    };
    let b64 = base64::engine::general_purpose::STANDARD.encode(&cap.png_bytes);
    Ok((meta, format!("data:image/png;base64,{b64}")))
}

#[tauri::command]
pub async fn run_ocr_region(
    app: AppHandle,
    state: State<'_, AppState>,
    norm_x: f64,
    norm_y: f64,
    norm_w: f64,
    norm_h: f64,
    lang: Option<String>,
) -> Result<ocr::OcrResultPayload, String> {
    ocr::run_ocr_region(&app, &state, norm_x, norm_y, norm_w, norm_h, lang).await
}

#[tauri::command]
pub fn cancel_ocr_overlay(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    if let Ok(mut guard) = state.ocr_capture.lock() {
        *guard = None;
    }
    if let Some(overlay) = app.get_webview_window("ocr-overlay") {
        let _ = overlay.close();
    }
    Ok(())
}

#[tauri::command]
pub fn get_ocr_capabilities() -> Result<ocr::OcrCapabilities, String> {
    ocr::get_ocr_capabilities()
}

#[tauri::command]
pub fn cancel_current_job(state: State<'_, AppState>) -> Result<(), String> {
    state.cancel_active_job();
    Ok(())
}

#[cfg(windows)]
#[tauri::command]
pub fn copy_files_to_clipboard(paths: Vec<String>) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::mem::size_of;
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Foundation::{HANDLE, HGLOBAL};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    use windows::Win32::System::Ole::CF_HDROP;
    use windows::Win32::UI::Shell::DROPFILES;

    let valid: Vec<String> = paths
        .into_iter()
        .filter(|p| Path::new(p).exists())
        .collect();
    if valid.is_empty() {
        return Err("Нет существующих файлов для копирования".to_string());
    }

    let mut utf16_chars: Vec<u16> = Vec::new();
    for p in &valid {
        utf16_chars.extend(OsStr::new(p).encode_wide());
        utf16_chars.push(0);
    }
    utf16_chars.push(0); // double null terminator

    let header_size = size_of::<DROPFILES>();
    let total_bytes = header_size + utf16_chars.len() * size_of::<u16>();

    unsafe {
        let hmem: HGLOBAL = GlobalAlloc(GMEM_MOVEABLE, total_bytes)
            .map_err(|e| format!("Ошибка выделения памяти буфера обмена: {e}"))?;
        let ptr = GlobalLock(hmem) as *mut u8;
        if ptr.is_null() {
            return Err("Не удалось заблокировать память буфера обмена".to_string());
        }

        let drop_files = DROPFILES {
            pFiles: header_size as u32,
            pt: windows::Win32::Foundation::POINT { x: 0, y: 0 },
            fNC: false.into(),
            fWide: true.into(),
        };
        std::ptr::copy_nonoverlapping(
            &drop_files as *const DROPFILES as *const u8,
            ptr,
            header_size,
        );
        std::ptr::copy_nonoverlapping(
            utf16_chars.as_ptr() as *const u8,
            ptr.add(header_size),
            utf16_chars.len() * size_of::<u16>(),
        );
        let _ = GlobalUnlock(hmem);

        OpenClipboard(None).map_err(|e| format!("Не удалось открыть буфер обмена: {e}"))?;
        let res = (|| -> Result<(), String> {
            EmptyClipboard().map_err(|e| format!("Ошибка очистки буфера обмена: {e}"))?;
            SetClipboardData(CF_HDROP.0 as u32, Some(HANDLE(hmem.0)))
                .map_err(|e| format!("Ошибка записи файлов в буфер обмена: {e}"))?;
            Ok(())
        })();
        let _ = CloseClipboard();
        res
    }
}

#[cfg(not(windows))]
#[tauri::command]
pub fn copy_files_to_clipboard(_paths: Vec<String>) -> Result<(), String> {
    Err("Доступно только на Windows".to_string())
}

#[tauri::command]
pub fn reveal_in_explorer(path: String) -> Result<(), String> {
    let target = Path::new(&path);
    let mut cmd = hidden_std_command(Path::new("explorer.exe"));
    if target.is_dir() {
        cmd.arg(&path);
    } else {
        cmd.arg(format!("/select,{}", path));
    }
    cmd.spawn()
        .map_err(|e| format!("Не удалось открыть Проводник: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn get_stats(state: State<'_, AppState>) -> Result<AppStats, String> {
    state
        .stats
        .lock()
        .map(|g| g.clone())
        .map_err(|_| "Ошибка чтения статистики".to_string())
}

#[tauri::command]
pub fn dismiss_donation_banner(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state
        .stats
        .lock()
        .map_err(|_| "Ошибка блокировки статистики".to_string())?;
    guard.donation_prompt_dismissed = true;
    save_stats(&guard)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    let mut s = state
        .settings
        .lock()
        .map(|g| g.clone())
        .map_err(|_| "Ошибка чтения настроек".to_string())?;
    s.is_portable = is_portable_installation();
    Ok(s)
}

#[tauri::command]
pub fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    let prev_hotkey = state
        .settings
        .lock()
        .map(|s| s.hotkey.clone())
        .unwrap_or_else(|_| "Alt+Shift+T".to_string());

    // Update global shortcut if changed
    if prev_hotkey != settings.hotkey {
        let gs = app.global_shortcut();
        if let Ok(old_sc) = prev_hotkey.parse::<Shortcut>() {
            let _ = gs.unregister(old_sc);
        }
        if let Ok(new_sc) = settings.hotkey.parse::<Shortcut>() {
            gs.register(new_sc)
                .map_err(|e| format!("Не удалось назначить хоткей '{}': {e}", settings.hotkey))?;
        } else {
            return Err(format!("Некорректный формат хоткея: {}", settings.hotkey));
        }
    }

    // Sync Windows autostart
    let autostart = app.autolaunch();
    if settings.autostart {
        let _ = autostart.enable();
    } else {
        let _ = autostart.disable();
    }

    // Sync always-on-top on main window + tray
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.set_always_on_top(settings.always_on_top);
    }
    if let Ok(guard) = state.tray_pin_item.lock() {
        if let Some(item) = guard.as_ref() {
            let _ = item.set_checked(settings.always_on_top);
        }
    }

    let mut clean = settings;
    clean.is_portable = is_portable_installation();
    save_settings_to_disk(&clean)?;
    if let Ok(mut guard) = state.settings.lock() {
        *guard = clean.clone();
    }
    Ok(clean)
}

#[tauri::command]
pub fn set_always_on_top(
    app: AppHandle,
    state: State<'_, AppState>,
    pinned: bool,
) -> Result<(), String> {
    if let Some(main) = app.get_webview_window("main") {
        main.set_always_on_top(pinned)
            .map_err(|e| format!("Ошибка закрепления окна: {e}"))?;
    }
    if let Ok(guard) = state.tray_pin_item.lock() {
        if let Some(item) = guard.as_ref() {
            let _ = item.set_checked(pinned);
        }
    }
    if let Ok(mut guard) = state.settings.lock() {
        guard.always_on_top = pinned;
        let _ = save_settings_to_disk(&guard);
    }
    let _ = app.emit("always-on-top-changed", pinned);
    Ok(())
}

#[tauri::command]
pub fn get_changelog() -> (String, String) {
    (
        env!("CARGO_PKG_VERSION").to_string(),
        EMBEDDED_CHANGELOG.to_string(),
    )
}

#[tauri::command]
pub async fn check_for_updates(
    state: State<'_, AppState>,
    silent: Option<bool>,
) -> Result<UpdateInfo, String> {
    let repo = state
        .settings
        .lock()
        .map(|s| s.github_repo.clone())
        .unwrap_or_else(|_| "peexthree/kitflow".to_string());
    check_github_updates(&repo, silent.unwrap_or(false)).await
}

#[tauri::command]
pub async fn install_update(download_url: String, is_portable: bool) -> Result<(), String> {
    download_and_install_update(&download_url, is_portable).await
}

#[tauri::command]
pub fn take_pending_files(state: State<'_, AppState>) -> Vec<String> {
    if let Ok(mut guard) = state.pending_context_files.lock() {
        let mut unique = Vec::new();
        for p in guard.drain(..) {
            if !unique.contains(&p) {
                unique.push(p);
            }
        }
        return unique;
    }
    Vec::new()
}

#[tauri::command]
pub fn open_external_target(target: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        let mut cmd = hidden_std_command(Path::new("cmd.exe"));
        cmd.args(["/C", "start", "", &target]);
        cmd.spawn()
            .map_err(|e| format!("Не удалось открыть ссылку: {e}"))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = target;
        Ok(())
    }
}
