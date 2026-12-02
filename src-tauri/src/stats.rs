use std::fs;
use std::path::PathBuf;

use crate::paths::{exe_dir, is_dir_writable, is_portable_installation, roaming_app_data_root};
use crate::state::{AppState, AppStats};

pub fn stats_file_path() -> PathBuf {
    if is_portable_installation() {
        if let Some(dir) = exe_dir() {
            let portable_stats = dir.join("stats.json");
            if portable_stats.exists() || is_dir_writable(&dir) {
                return portable_stats;
            }
        }
    }
    roaming_app_data_root().join("stats.json")
}

pub fn load_stats() -> AppStats {
    let path = stats_file_path();
    let Ok(raw) = fs::read_to_string(&path) else {
        return AppStats::default();
    };
    serde_json::from_str::<AppStats>(&raw).unwrap_or_default()
}

pub fn save_stats(stats: &AppStats) -> Result<(), String> {
    let path = stats_file_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Не удалось создать папку статистики: {e}"))?;
    }
    let json = serde_json::to_string_pretty(stats)
        .map_err(|e| format!("Ошибка сериализации статистики: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("Не удалось сохранить статистику: {e}"))
}

pub fn record_job_completion(state: &AppState, files_count: usize, bytes_saved: i64) {
    if files_count == 0 {
        return;
    }
    if let Ok(mut guard) = state.stats.lock() {
        guard.files_processed = guard.files_processed.saturating_add(files_count as u64);
        if bytes_saved > 0 {
            guard.bytes_saved = guard.bytes_saved.saturating_add(bytes_saved as u64);
        }
        let _ = save_stats(&guard);
    }
}
