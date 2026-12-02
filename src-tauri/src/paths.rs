use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

use crate::state::AppState;

pub fn local_app_data_root() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("KITflow")
}

pub fn roaming_app_data_root() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(local_app_data_root)
        .join("KITflow")
}

pub fn is_dir_writable(dir: &Path) -> bool {
    if !dir.is_dir() {
        return false;
    }
    let probe = dir.join(format!(".kitflow_write_test_{}", std::process::id()));
    match fs::File::create(&probe) {
        Ok(f) => {
            drop(f);
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

pub fn runtime_dir() -> PathBuf {
    if is_portable_installation() {
        if let Some(dir) = exe_dir() {
            let portable_rt = dir.join("runtime");
            if portable_rt.exists() || is_dir_writable(&dir) {
                return portable_rt;
            }
        }
    }
    local_app_data_root().join("runtime")
}

pub fn portable_webview_data_dir() -> Option<PathBuf> {
    if !is_portable_installation() {
        return None;
    }
    let dir = exe_dir()?;
    let wv = dir.join("webview_data");
    if wv.exists() || is_dir_writable(&dir) {
        Some(wv)
    } else {
        None
    }
}

pub fn temp_root_dir() -> PathBuf {
    std::env::temp_dir().join("KITflow")
}

pub fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
}

pub fn is_portable_installation() -> bool {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(name) = exe.file_name().and_then(|s| s.to_str()) {
            if name.to_ascii_lowercase().contains("portable") {
                return true;
            }
        }
    }
    let Some(dir) = exe_dir() else {
        return false;
    };
    let has_uninstall = dir.join("uninstall.exe").exists()
        || dir.join("unins000.exe").exists()
        || dir.join("Uninstall.exe").exists();
    if has_uninstall {
        return false;
    }
    // Check if settings.json or .portable sits next to the executable
    if dir.join("settings.json").exists() || dir.join(".portable").exists() {
        return true;
    }
    // Avoid treating cargo target/debug or Program Files as portable unless explicit
    let dir_str = dir.to_string_lossy().to_lowercase();
    !(dir_str.contains("program files") || dir_str.contains("target\\"))
}

/// RAII temp directory guard inside %TEMP%\KITflow\<job_id>
/// Guarantees temp files are removed on completion, error, or cancellation.
pub struct TempDirGuard {
    pub path: PathBuf,
}

impl TempDirGuard {
    pub fn new(prefix: &str) -> Result<Self, String> {
        let id = format!(
            "{}_{}_{}",
            prefix,
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        );
        let path = temp_root_dir().join(id);
        fs::create_dir_all(&path)
            .map_err(|e| format!("Не удалось создать временную папку: {e}"))?;
        Ok(Self { path })
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

pub fn cleanup_stale_temp() {
    let root = temp_root_dir();
    if root.exists() {
        let _ = fs::remove_dir_all(&root);
    }
}

pub fn unique_output_path(
    source_path: &Path,
    suffix: &str,
    new_ext: Option<&str>,
    custom_output_dir: Option<&str>,
) -> Result<PathBuf, String> {
    let parent = match custom_output_dir.filter(|s| !s.trim().is_empty()) {
        Some(dir) => {
            let p = PathBuf::from(dir);
            fs::create_dir_all(&p)
                .map_err(|e| format!("Не удалось создать папку вывода: {e}"))?;
            p
        }
        None => source_path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from(".")),
    };

    let stem = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");
    let ext = new_ext
        .map(|e| e.trim_start_matches('.').to_string())
        .or_else(|| {
            source_path
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_string())
        })
        .unwrap_or_default();

    let build_name = |idx: Option<usize>| -> String {
        let idx_part = idx.map(|i| format!("_{i}")).unwrap_or_default();
        if ext.is_empty() {
            format!("{stem}{suffix}{idx_part}")
        } else {
            format!("{stem}{suffix}{idx_part}.{ext}")
        }
    };

    let candidate = parent.join(build_name(None));
    if !candidate.exists() && candidate != source_path {
        return Ok(candidate);
    }

    for i in 1..10_000 {
        let numbered = parent.join(build_name(Some(i)));
        if !numbered.exists() && numbered != source_path {
            return Ok(numbered);
        }
    }

    Err("Не удалось подобрать уникальное имя выходного файла".to_string())
}

pub fn unique_folder_path(
    source_path: &Path,
    suffix: &str,
    custom_output_dir: Option<&str>,
) -> Result<PathBuf, String> {
    let parent = match custom_output_dir.filter(|s| !s.trim().is_empty()) {
        Some(dir) => {
            let p = PathBuf::from(dir);
            fs::create_dir_all(&p)
                .map_err(|e| format!("Не удалось создать папку вывода: {e}"))?;
            p
        }
        None => source_path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from(".")),
    };

    let stem = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");

    let candidate = parent.join(format!("{stem}{suffix}"));
    if !candidate.exists() {
        fs::create_dir_all(&candidate)
            .map_err(|e| format!("Не удалось создать папку результатов: {e}"))?;
        return Ok(candidate);
    }

    for i in 1..10_000 {
        let numbered = parent.join(format!("{stem}{suffix}_{i}"));
        if !numbered.exists() {
            fs::create_dir_all(&numbered)
                .map_err(|e| format!("Не удалось создать папку результатов: {e}"))?;
            return Ok(numbered);
        }
    }

    Err("Не удалось создать папку для страниц".to_string())
}

pub fn hidden_std_command(program: &Path) -> std::process::Command {
    let mut cmd = std::process::Command::new(program);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

pub fn hidden_tokio_command(program: &Path) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.stdin(Stdio::null());
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());
    cmd
}

pub fn kill_process_tree(pid: u32) {
    #[cfg(windows)]
    {
        let mut cmd = std::process::Command::new("taskkill");
        cmd.args(["/F", "/T", "/PID", &pid.to_string()]);
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd.stdout(Stdio::null()).stderr(Stdio::null());
        let _ = cmd.status();
    }
}

pub async fn run_cancellable_command(
    mut cmd: Command,
    state: &AppState,
    cancel: &CancellationToken,
) -> Result<(i32, String, String), String> {
    if cancel.is_cancelled() {
        return Err("Операция отменена".to_string());
    }

    let child = cmd
        .spawn()
        .map_err(|e| format!("Не удалось запустить процесс: {e}"))?;

    let pid = child.id();
    if let Some(p) = pid {
        state.register_pid(p);
    }

    let wait_fut = child.wait_with_output();
    tokio::pin!(wait_fut);

    let output = tokio::select! {
        res = &mut wait_fut => {
            if let Some(p) = pid {
                state.unregister_pid(p);
            }
            res.map_err(|e| format!("Ошибка ожидания процесса: {e}"))?
        }
        _ = cancel.cancelled() => {
            if let Some(p) = pid {
                state.unregister_pid(p);
                kill_process_tree(p);
            }
            return Err("Операция отменена пользователем".to_string());
        }
    };

    let code = output.status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    Ok((code, stdout, stderr))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn unique_output_path_avoids_collisions() {
        let dir = TempDirGuard::new("test_unique").unwrap();
        let src = dir.path.join("photo.jpg");
        fs::File::create(&src).unwrap().write_all(b"abc").unwrap();

        let first = unique_output_path(&src, "_nobg", Some("png"), None).unwrap();
        assert_eq!(first.file_name().unwrap().to_string_lossy(), "photo_nobg.png");
        fs::File::create(&first).unwrap();

        let second = unique_output_path(&src, "_nobg", Some("png"), None).unwrap();
        assert_eq!(second.file_name().unwrap().to_string_lossy(), "photo_nobg_1.png");
        fs::File::create(&second).unwrap();

        let third = unique_output_path(&src, "_nobg", Some("png"), None).unwrap();
        assert_eq!(third.file_name().unwrap().to_string_lossy(), "photo_nobg_2.png");
    }
}
