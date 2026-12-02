use std::fs;
use std::path::PathBuf;

use crate::paths::{exe_dir, is_portable_installation, roaming_app_data_root};
use crate::state::AppSettings;

pub fn settings_file_path() -> PathBuf {
    if is_portable_installation() {
        if let Some(dir) = exe_dir() {
            return dir.join("settings.json");
        }
    }
    roaming_app_data_root().join("settings.json")
}

pub fn load_settings() -> AppSettings {
    let path = settings_file_path();
    let mut settings = fs::read_to_string(&path)
        .ok()
        .and_then(|raw| serde_json::from_str::<AppSettings>(&raw).ok())
        .unwrap_or_default();
    settings.is_portable = is_portable_installation();
    settings
}

pub fn save_settings_to_disk(settings: &AppSettings) -> Result<(), String> {
    let path = settings_file_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Не удалось создать папку настроек: {e}"))?;
    }
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Ошибка сериализации настроек: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("Не удалось сохранить настройки: {e}"))
}
