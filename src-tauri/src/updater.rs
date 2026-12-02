use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;

use crate::paths::{exe_dir, hidden_std_command, is_portable_installation, temp_root_dir};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub available: bool,
    pub current_version: String,
    pub latest_version: String,
    pub release_notes: String,
    pub download_url: Option<String>,
    pub is_portable: bool,
    pub release_page_url: String,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    html_url: String,
    body: Option<String>,
    assets: Vec<GitHubAsset>,
}

fn parse_semver(v: &str) -> Option<(u64, u64, u64)> {
    let clean = v.trim().trim_start_matches('v').split('-').next()?;
    let mut parts = clean.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(latest: &str, current: &str) -> bool {
    match (parse_semver(latest), parse_semver(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

pub async fn check_github_updates(github_repo: &str, silent_if_offline: bool) -> Result<UpdateInfo, String> {
    let current_ver = env!("CARGO_PKG_VERSION").to_string();
    let is_portable = is_portable_installation();
    let repo = github_repo.trim().trim_matches('/');

    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let client = reqwest::Client::builder()
        .user_agent(format!("KITflow/{current_ver}"))
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("Ошибка HTTP-клиента: {e}"))?;

    let resp = match client.get(&url).send().await {
        Ok(r) => r,
        Err(e) => {
            if silent_if_offline {
                return Ok(UpdateInfo {
                    available: false,
                    current_version: current_ver.clone(),
                    latest_version: current_ver,
                    release_notes: String::new(),
                    download_url: None,
                    is_portable,
                    release_page_url: format!("https://github.com/{repo}/releases"),
                });
            }
            return Err(format!("Не удалось проверить обновления: {e}"));
        }
    };

    if resp.status().as_u16() == 404 {
        return Ok(UpdateInfo {
            available: false,
            current_version: current_ver.clone(),
            latest_version: current_ver,
            release_notes: String::new(),
            download_url: None,
            is_portable,
            release_page_url: format!("https://github.com/{repo}/releases"),
        });
    }

    if !resp.status().is_success() {
        let status = resp.status();
        if silent_if_offline {
            return Ok(UpdateInfo {
                available: false,
                current_version: current_ver.clone(),
                latest_version: current_ver,
                release_notes: String::new(),
                download_url: None,
                is_portable,
                release_page_url: format!("https://github.com/{repo}/releases"),
            });
        }
        return Err(format!("GitHub API вернул статус {status}"));
    }

    let release: GitHubRelease = resp
        .json()
        .await
        .map_err(|e| format!("Ошибка разбора ответа GitHub Releases: {e}"))?;

    let latest_clean = release.tag_name.trim().trim_start_matches('v').to_string();
    let available = is_newer_version(&latest_clean, &current_ver);

    let download_url = if is_portable {
        release
            .assets
            .iter()
            .find(|a| a.name.to_lowercase().ends_with(".zip"))
            .map(|a| a.browser_download_url.clone())
    } else {
        release
            .assets
            .iter()
            .find(|a| a.name.to_lowercase().ends_with("-setup.exe") || a.name.to_lowercase().ends_with(".exe"))
            .map(|a| a.browser_download_url.clone())
    };

    Ok(UpdateInfo {
        available,
        current_version: current_ver,
        latest_version: latest_clean,
        release_notes: release.body.unwrap_or_default(),
        download_url,
        is_portable,
        release_page_url: release.html_url,
    })
}

fn is_allowed_update_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.starts_with("https://github.com/")
        || lower.starts_with("https://objects.githubusercontent.com/")
        || lower.starts_with("https://release-assets.githubusercontent.com/")
        || lower.starts_with("https://codeload.github.com/")
}

pub async fn download_and_install_update(download_url: &str, is_portable: bool) -> Result<(), String> {
    if !is_allowed_update_url(download_url) {
        return Err("Недопустимый источник обновления (разрешён только GitHub HTTPS)".to_string());
    }

    let temp_dir = temp_root_dir().join(format!("update_{}", std::process::id()));
    fs::create_dir_all(&temp_dir).map_err(|e| format!("Не удалось создать папку обновления: {e}"))?;

    let client = reqwest::Client::builder()
        .user_agent(format!("KITflow/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| format!("Ошибка HTTP-клиента: {e}"))?;

    let resp = client
        .get(download_url)
        .send()
        .await
        .map_err(|e| format!("Не удалось скачать обновление: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Ошибка скачивания обновления: HTTP {}", resp.status()));
    }

    let file_name = if is_portable {
        "KITflow_update.zip"
    } else {
        "KITflow_setup.exe"
    };
    let dl_path = temp_dir.join(file_name);

    let mut out = File::create(&dl_path).map_err(|e| format!("Ошибка создания файла обновления: {e}"))?;
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let bytes = chunk.map_err(|e| format!("Ошибка загрузки обновления: {e}"))?;
        out.write_all(&bytes)
            .map_err(|e| format!("Ошибка записи обновления: {e}"))?;
    }
    drop(out);

    if !is_portable {
        // Silent NSIS update and exit current process
        let mut cmd = hidden_std_command(&dl_path);
        cmd.arg("/S");
        cmd.spawn()
            .map_err(|e| format!("Не удалось запустить установщик обновления: {e}"))?;
        std::process::exit(0);
    }

    // Portable update: unpack zip, write hidden .cmd updater that preserves settings.json
    let unpack_dir = temp_dir.join("unpacked");
    fs::create_dir_all(&unpack_dir).map_err(|e| format!("Ошибка распаковки zip: {e}"))?;

    let zip_file = File::open(&dl_path).map_err(|e| format!("Ошибка открытия zip: {e}"))?;
    let mut archive = zip::ZipArchive::new(zip_file).map_err(|e| format!("Повреждённый zip: {e}"))?;
    archive
        .extract(&unpack_dir)
        .map_err(|e| format!("Ошибка извлечения zip обновления: {e}"))?;

    let target_dir = exe_dir().ok_or_else(|| "Не удалось определить папку программы".to_string())?;
    let current_exe = std::env::current_exe().map_err(|e| format!("Не удалось определить путь exe: {e}"))?;

    // Check if archive nested files inside a single folder
    let source_root: PathBuf = {
        let direct_exe = unpack_dir.join("KITflow.exe");
        if direct_exe.exists() {
            unpack_dir.clone()
        } else if let Ok(entries) = fs::read_dir(&unpack_dir) {
            entries
                .flatten()
                .map(|e| e.path())
                .find(|p| p.is_dir() && p.join("KITflow.exe").exists())
                .unwrap_or_else(|| unpack_dir.clone())
        } else {
            unpack_dir.clone()
        }
    };

    let current_exe_name = current_exe
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("KITflow.exe");
    let copy_step = if current_exe_name.eq_ignore_ascii_case("KITflow.exe") {
        "robocopy $env:KITFLOW_SRC $env:KITFLOW_DST /E /XF settings.json stats.json /XD runtime webview_data /NFL /NDL /NJH /NJS /NC /NS /NP | Out-Null"
    } else {
        "Copy-Item -LiteralPath (Join-Path $env:KITFLOW_SRC 'KITflow.exe') -Destination $env:KITFLOW_EXE -Force"
    };

    let ps_path = temp_dir.join("apply_portable_update.ps1");
    let script = format!(
        "$ErrorActionPreference = 'SilentlyContinue'\r\n\
         if ($env:KITFLOW_PID) {{ Wait-Process -Id ([int]$env:KITFLOW_PID) -Timeout 15 }}\r\n\
         Start-Sleep -Milliseconds 400\r\n\
         {copy_step}\r\n\
         Start-Process -FilePath $env:KITFLOW_EXE\r\n\
         Start-Sleep -Milliseconds 500\r\n\
         Remove-Item -LiteralPath $env:KITFLOW_TMP -Recurse -Force\r\n"
    );
    fs::write(&ps_path, script).map_err(|e| format!("Ошибка создания скрипта обновления: {e}"))?;

    let mut cmd = hidden_std_command(Path::new("powershell.exe"));
    cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&ps_path)
        .env("KITFLOW_PID", std::process::id().to_string())
        .env("KITFLOW_SRC", &source_root)
        .env("KITFLOW_DST", &target_dir)
        .env("KITFLOW_EXE", &current_exe)
        .env("KITFLOW_TMP", &temp_dir);
    cmd.spawn()
        .map_err(|e| format!("Не удалось запустить скрипт обновления: {e}"))?;

    std::process::exit(0);
}

use std::path::Path;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_works() {
        assert!(is_newer_version("0.2.0", "0.1.0"));
        assert!(is_newer_version("v1.4.2", "1.4.1"));
        assert!(!is_newer_version("0.1.0", "0.1.0"));
        assert!(!is_newer_version("0.0.9", "0.1.0"));
    }
}
