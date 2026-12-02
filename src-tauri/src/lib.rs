pub mod commands;
pub mod downloader;
pub mod modules;
pub mod paths;
pub mod settings;
pub mod state;
pub mod stats;
pub mod updater;

use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::Duration;
use tauri::menu::{CheckMenuItemBuilder, MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::paths::{cleanup_stale_temp, portable_webview_data_dir};
use crate::settings::{load_settings, save_settings_to_disk};
use crate::state::{AppState, FilesFromContextMenuPayload};
use crate::stats::load_stats;

fn collect_file_args<I, S>(args: I) -> Vec<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter()
        .skip(1)
        .filter_map(|raw| {
            let s = raw.as_ref().trim();
            if s.is_empty() || s.starts_with('-') {
                return None;
            }
            let p = Path::new(s);
            if p.is_file() {
                Some(p.to_string_lossy().to_string())
            } else {
                None
            }
        })
        .collect()
}

fn enqueue_and_flush_context_files(app: &AppHandle, new_paths: Vec<String>) {
    let state = app.state::<AppState>();
    if !new_paths.is_empty() {
        if let Ok(mut guard) = state.pending_context_files.lock() {
            for p in new_paths {
                if !guard.contains(&p) {
                    guard.push(p);
                }
            }
        }
    }

    // 200ms collector buffer so 15 simultaneous Explorer context-menu launches merge into one batch
    if !state.collector_scheduled.swap(true, Ordering::SeqCst) {
        let app_handle = app.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_millis(200)).await;
            let state_ref = app_handle.state::<AppState>();
            state_ref.collector_scheduled.store(false, Ordering::SeqCst);

            let drained: Vec<String> = {
                if let Ok(mut guard) = state_ref.pending_context_files.lock() {
                    std::mem::take(&mut *guard)
                } else {
                    Vec::new()
                }
            };

            if let Some(main) = app_handle.get_webview_window("main") {
                let _ = main.show();
                let _ = main.unminimize();
                let _ = main.set_focus();
            }

            if !drained.is_empty() {
                let _ = app_handle.emit(
                    "files-from-context-menu",
                    FilesFromContextMenuPayload { paths: drained },
                );
            }
        });
    }
}

fn show_main_window(app: &AppHandle) {
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.show();
        let _ = main.unminimize();
        let _ = main.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    cleanup_stale_temp();

    let initial_settings = load_settings();
    let initial_stats = load_stats();
    let initial_files = collect_file_args(std::env::args());

    let app_state = AppState::new(initial_settings.clone(), initial_stats);
    if !initial_files.is_empty() {
        if let Ok(mut guard) = app_state.pending_context_files.lock() {
            *guard = initial_files;
        }
    }

    tauri::Builder::default()
        .manage(app_state)
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            let paths = collect_file_args(argv);
            enqueue_and_flush_context_files(app, paths);
        }))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        let app_handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            let state = app_handle.state::<AppState>();
                            let _ = crate::modules::ocr::start_screen_ocr(&app_handle, &state).await;
                        });
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .setup(move |app| {
            let handle = app.handle().clone();

            // Create main window from config, redirecting WebView2 data dir locally in Portable mode
            let main_window = if let Some(win_cfg) = app.config().app.windows.first() {
                let mut builder = tauri::WebviewWindowBuilder::from_config(&handle, win_cfg)?;
                if let Some(wv_dir) = portable_webview_data_dir() {
                    let _ = std::fs::create_dir_all(&wv_dir);
                    builder = builder.data_directory(wv_dir);
                }
                builder.build()?
            } else {
                handle
                    .get_webview_window("main")
                    .ok_or_else(|| "Main window missing".to_string())?
            };

            // Apply saved always-on-top setting
            let _ = main_window.set_always_on_top(initial_settings.always_on_top);

            // Register global shortcut (default Alt+Shift+T)
            if let Ok(shortcut) = initial_settings.hotkey.parse::<Shortcut>() {
                let _ = handle.global_shortcut().register(shortcut);
            }

            // Build system tray menu (localized to initial language)
            let is_en = initial_settings.language == "en";
            let open_item = MenuItemBuilder::with_id(
                "open",
                if is_en { "Open KITflow" } else { "Открыть KITflow" },
            )
            .build(app)?;
            let ocr_item = MenuItemBuilder::with_id(
                "ocr",
                if is_en {
                    format!("Screen OCR ({})", initial_settings.hotkey)
                } else {
                    format!("Распознать текст с экрана ({})", initial_settings.hotkey)
                },
            )
            .build(app)?;
            let pin_item = CheckMenuItemBuilder::with_id(
                "pin",
                if is_en { "Always on top" } else { "Поверх всех окон" },
            )
            .checked(initial_settings.always_on_top)
            .build(app)?;
            let update_item = MenuItemBuilder::with_id(
                "update",
                if is_en { "Check for updates" } else { "Проверить обновления" },
            )
            .build(app)?;
            let quit_item = MenuItemBuilder::with_id(
                "quit",
                if is_en { "Quit" } else { "Выход" },
            )
            .build(app)?;

            if let Ok(mut guard) = handle.state::<AppState>().tray_pin_item.lock() {
                *guard = Some(pin_item.clone());
            }

            let tray_menu = MenuBuilder::new(app)
                .items(&[&open_item, &ocr_item, &pin_item])
                .separator()
                .items(&[&update_item, &quit_item])
                .build()?;

            let icon = app
                .default_window_icon()
                .cloned()
                .unwrap_or_else(|| tauri::image::Image::new(&[], 0, 0));

            TrayIconBuilder::with_id("main-tray")
                .icon(icon)
                .tooltip("KITflow")
                .menu(&tray_menu)
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main_window(tray.app_handle());
                    }
                })
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "open" => show_main_window(app),
                    "ocr" => {
                        let app_handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            let state = app_handle.state::<AppState>();
                            let _ = crate::modules::ocr::start_screen_ocr(&app_handle, &state).await;
                        });
                    }
                    "pin" => {
                        let state = app.state::<AppState>();
                        let next = state
                            .settings
                            .lock()
                            .map(|s| !s.always_on_top)
                            .unwrap_or(true);
                        if let Some(main) = app.get_webview_window("main") {
                            let _ = main.set_always_on_top(next);
                        }
                        if let Ok(guard) = state.tray_pin_item.lock() {
                            if let Some(item) = guard.as_ref() {
                                let _ = item.set_checked(next);
                            }
                        }
                        if let Ok(mut guard) = state.settings.lock() {
                            guard.always_on_top = next;
                            let _ = save_settings_to_disk(&guard);
                        }
                        let _ = app.emit("always-on-top-changed", next);
                    }
                    "update" => {
                        show_main_window(app);
                        let _ = app.emit("trigger-update-check", ());
                    }
                    "quit" => {
                        app.state::<AppState>().cancel_active_job();
                        cleanup_stale_temp();
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::check_dependencies,
            commands::download_dependency,
            commands::cancel_dependency_download,
            commands::run_pdf_merge,
            commands::run_pdf_compress,
            commands::run_pdf_watermark,
            commands::run_pdf_split,
            commands::run_bg_remove,
            commands::run_video_compress,
            commands::run_video_to_mp4,
            commands::run_video_to_mp3,
            commands::run_video_to_gif,
            commands::run_video_mute,
            commands::run_video_trim,
            commands::run_convert_images,
            commands::run_strip_exif,
            commands::run_create_zip,
            commands::run_office_to_pdf,
            commands::run_ocr_image,
            commands::start_screen_ocr,
            commands::rerun_last_screen_ocr,
            commands::get_ocr_capture_data,
            commands::run_ocr_region,
            commands::cancel_ocr_overlay,
            commands::get_ocr_capabilities,
            commands::cancel_current_job,
            commands::copy_files_to_clipboard,
            commands::reveal_in_explorer,
            commands::expand_dropped_paths,
            commands::save_clipboard_image,
            commands::get_stats,
            commands::dismiss_donation_banner,
            commands::get_settings,
            commands::save_settings,
            commands::set_always_on_top,
            commands::get_changelog,
            commands::check_for_updates,
            commands::install_update,
            commands::take_pending_files,
            commands::open_external_target,
        ])
        .run(tauri::generate_context!())
        .expect("error while running KITflow application");
}
