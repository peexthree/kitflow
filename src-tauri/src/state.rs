use serde::{Deserialize, Serialize};
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use tauri::menu::CheckMenuItem;
use tauri::Wry;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub language: String,
    #[serde(rename = "outputDir")]
    pub output_dir: Option<String>,
    pub hotkey: String,
    pub autostart: bool,
    #[serde(rename = "alwaysOnTop")]
    pub always_on_top: bool,
    #[serde(rename = "useDirectMl")]
    pub use_direct_ml: bool,
    #[serde(rename = "githubRepo")]
    pub github_repo: String,
    #[serde(rename = "mirrorReleaseTag")]
    pub mirror_release_tag: String,
    #[serde(rename = "isPortable")]
    pub is_portable: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: "ru".to_string(),
            output_dir: None,
            hotkey: "Alt+Shift+T".to_string(),
            autostart: false,
            always_on_top: false,
            use_direct_ml: true,
            github_repo: "peexthree/kitflow".to_string(),
            mirror_release_tag: "deps-v1".to_string(),
            is_portable: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct AppStats {
    pub files_processed: u64,
    pub bytes_saved: u64,
    pub donation_prompt_dismissed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkippedFile {
    pub path: String,
    pub file_name: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobResult {
    pub output_paths: Vec<String>,
    pub processed_count: usize,
    pub total_count: usize,
    pub total_input_bytes: u64,
    pub total_output_bytes: u64,
    pub bytes_saved: i64,
    pub skipped_files: Vec<SkippedFile>,
    pub cancelled: bool,
    pub notice: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobProgressPayload {
    pub current: usize,
    pub total: usize,
    pub percent: u32,
    pub file_name: String,
    pub stage: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgressPayload {
    pub tool: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub stage: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilesFromContextMenuPayload {
    pub paths: Vec<String>,
}

pub struct CapturedScreen {
    pub rgba: Vec<u8>,
    pub png_bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub monitor_x: i32,
    pub monitor_y: i32,
    pub monitor_width: u32,
    pub monitor_height: u32,
    pub scale_factor: f64,
}

pub struct AppState {
    pub job_cancel_token: Mutex<Option<CancellationToken>>,
    pub download_cancel_token: Mutex<Option<CancellationToken>>,
    pub active_pids: Mutex<Vec<u32>>,
    pub pending_context_files: Mutex<Vec<String>>,
    pub collector_scheduled: AtomicBool,
    pub ocr_capture: Mutex<Option<CapturedScreen>>,
    pub last_ocr_crop: Mutex<Option<(Vec<u8>, u32, u32)>>,
    pub settings: Mutex<AppSettings>,
    pub stats: Mutex<AppStats>,
    pub tray_pin_item: Mutex<Option<CheckMenuItem<Wry>>>,
}

impl AppState {
    pub fn new(settings: AppSettings, stats: AppStats) -> Self {
        Self {
            job_cancel_token: Mutex::new(None),
            download_cancel_token: Mutex::new(None),
            active_pids: Mutex::new(Vec::new()),
            pending_context_files: Mutex::new(Vec::new()),
            collector_scheduled: AtomicBool::new(false),
            ocr_capture: Mutex::new(None),
            last_ocr_crop: Mutex::new(None),
            settings: Mutex::new(settings),
            stats: Mutex::new(stats),
            tray_pin_item: Mutex::new(None),
        }
    }

    pub fn start_new_job_token(&self) -> CancellationToken {
        let token = CancellationToken::new();
        if let Ok(mut guard) = self.job_cancel_token.lock() {
            if let Some(prev) = guard.take() {
                prev.cancel();
            }
            *guard = Some(token.clone());
        }
        token
    }

    pub fn clear_job_token(&self) {
        if let Ok(mut guard) = self.job_cancel_token.lock() {
            *guard = None;
        }
    }

    pub fn cancel_active_job(&self) {
        if let Ok(guard) = self.job_cancel_token.lock() {
            if let Some(token) = guard.as_ref() {
                token.cancel();
            }
        }
        let pids: Vec<u32> = {
            if let Ok(mut guard) = self.active_pids.lock() {
                std::mem::take(&mut *guard)
            } else {
                Vec::new()
            }
        };
        for pid in pids {
            crate::paths::kill_process_tree(pid);
        }
    }

    pub fn register_pid(&self, pid: u32) {
        if let Ok(mut guard) = self.active_pids.lock() {
            guard.push(pid);
        }
    }

    pub fn unregister_pid(&self, pid: u32) {
        if let Ok(mut guard) = self.active_pids.lock() {
            guard.retain(|&p| p != pid);
        }
    }
}
