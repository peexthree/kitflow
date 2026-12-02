use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};
use tokio_util::sync::CancellationToken;

use crate::paths::{runtime_dir, temp_root_dir};
use crate::state::{AppState, DownloadProgressPayload};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct RuntimeManifest {
    file_hashes: HashMap<String, String>,
}

struct DownloadSource {
    url: &'static str,
    sha256: &'static str,
    mirror_asset: &'static str,
}

const FFMPEG_SOURCES: &[DownloadSource] = &[
    DownloadSource {
        url: "https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases/download/autobuild-2026-10-31-12-59/ffmpeg-n8.1.3-27-g8dca1586f4-win64-gpl-8.1.zip",
        sha256: "401dffcf14c301082e1fc03b0bc876b92ea676bfc521fc56e80a1537d137034f",
        mirror_asset: "ffmpeg-win64-gpl.zip",
    },
    DownloadSource {
        url: "https://github.com/GyanD/codexffmpeg/releases/download/9.1/ffmpeg-9.1-essentials_build.zip",
        sha256: "b9bbbb3acece000cbeec994f856649354e52c773807841e78908374b24d658fd",
        mirror_asset: "ffmpeg-essentials.zip",
    },
];

const GHOSTSCRIPT_SOURCE: DownloadSource = DownloadSource {
    url: "https://conda.anaconda.org/conda-forge/win-64/ghostscript-10.08.0-hac47afa_0.conda",
    sha256: "512be9413c58b0ad3a2cd95a63eaea73cbe32d9a6b9170c848bf825694a4adb0",
    mirror_asset: "ghostscript-10.08.0-win64.conda",
};

const ISNET_MODEL_SOURCE: DownloadSource = DownloadSource {
    url: "https://github.com/danielgatis/rembg/releases/download/v0.0.0/isnet-general-use.onnx",
    sha256: "60920e99c45464f2ba57bee2ad08c919a52bbf852739e96947fbb4358c0d964a",
    mirror_asset: "isnet-general-use.onnx",
};

const ORT_DLL_SOURCE: DownloadSource = DownloadSource {
    url: "https://api.nuget.org/v3-flatcontainer/microsoft.ml.onnxruntime.directml/1.24.4/microsoft.ml.onnxruntime.directml.1.24.4.nupkg",
    sha256: "57e9f11b73437bef7a309496135d4c1f96b1a8e9ddba60013fa27bfc1d788681",
    mirror_asset: "onnxruntime-directml-1.24.4.nupkg",
};

pub fn ffmpeg_exe_path() -> PathBuf {
    runtime_dir().join("ffmpeg").join("ffmpeg.exe")
}

pub fn ffprobe_exe_path() -> PathBuf {
    runtime_dir().join("ffmpeg").join("ffprobe.exe")
}

pub fn ghostscript_exe_path() -> PathBuf {
    runtime_dir()
        .join("ghostscript")
        .join("Library")
        .join("bin")
        .join("gswin64c.exe")
}

pub fn ghostscript_lib_paths() -> Vec<PathBuf> {
    let base = runtime_dir()
        .join("ghostscript")
        .join("Library")
        .join("share")
        .join("ghostscript");
    let mut dirs = Vec::new();
    if let Ok(entries) = fs::read_dir(&base) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                let res_init = p.join("Resource").join("Init");
                let lib_dir = p.join("lib");
                if res_init.exists() {
                    dirs.push(res_init);
                }
                if lib_dir.exists() {
                    dirs.push(lib_dir);
                }
            }
        }
    }
    dirs
}

pub fn onnx_model_path() -> PathBuf {
    runtime_dir().join("onnx").join("isnet-general-use.onnx")
}

pub fn onnx_dll_path() -> PathBuf {
    runtime_dir().join("onnx").join("onnxruntime.dll")
}

fn manifest_path() -> PathBuf {
    runtime_dir().join(".manifest.json")
}

fn load_manifest() -> RuntimeManifest {
    fs::read_to_string(manifest_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_manifest(manifest: &RuntimeManifest) -> Result<(), String> {
    let dir = runtime_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Не удалось создать папку runtime: {e}"))?;
    let json = serde_json::to_string_pretty(manifest)
        .map_err(|e| format!("Ошибка сериализации манифеста: {e}"))?;
    fs::write(manifest_path(), json).map_err(|e| format!("Ошибка сохранения манифеста: {e}"))
}

pub fn compute_file_sha256(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| format!("Не удалось открыть файл для SHA-256: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 1024 * 128];
    loop {
        let n = file.read(&mut buf).map_err(|e| format!("Ошибка чтения при SHA-256: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

fn verify_recorded_file(path: &Path, key: &str, manifest: &RuntimeManifest) -> bool {
    if !path.is_file() {
        return false;
    }
    if let Some(expected_hash) = manifest.file_hashes.get(key) {
        if let Ok(actual) = compute_file_sha256(path) {
            return actual.eq_ignore_ascii_case(expected_hash);
        }
        return false;
    }
    false
}

pub fn is_tool_ready(tool: &str) -> bool {
    let manifest = load_manifest();
    match tool {
        "ffmpeg" => {
            verify_recorded_file(&ffmpeg_exe_path(), "ffmpeg.exe", &manifest)
                && verify_recorded_file(&ffprobe_exe_path(), "ffprobe.exe", &manifest)
        }
        "ghostscript" => {
            let gs_dir = runtime_dir().join("ghostscript").join("Library").join("bin");
            verify_recorded_file(&ghostscript_exe_path(), "gswin64c.exe", &manifest)
                && gs_dir.join("gsdll64.dll").is_file()
        }
        "onnx_bg" => {
            verify_recorded_file(&onnx_model_path(), "isnet-general-use.onnx", &manifest)
                && verify_recorded_file(&onnx_dll_path(), "onnxruntime.dll", &manifest)
        }
        _ => false,
    }
}

pub fn check_tools_map(tools: &[String]) -> HashMap<String, bool> {
    let mut map = HashMap::new();
    for t in tools {
        map.insert(t.clone(), is_tool_ready(t));
    }
    map
}

fn emit_progress(
    app: &AppHandle,
    tool: &str,
    downloaded_bytes: u64,
    total_bytes: u64,
    stage: Option<&str>,
) {
    let _ = app.emit(
        "download-progress",
        DownloadProgressPayload {
            tool: tool.to_string(),
            downloaded_bytes,
            total_bytes,
            stage: stage.map(|s| s.to_string()),
        },
    );
}

async fn download_with_sha256(
    app: &AppHandle,
    tool: &str,
    candidates: &[(&str, &str)],
    dest_file: &Path,
    cancel: &CancellationToken,
) -> Result<(), String> {
    if let Some(parent) = dest_file.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Не удалось создать папку загрузки: {e}"))?;
    }

    let client = reqwest::Client::builder()
        .user_agent(format!("KITflow/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| format!("Ошибка HTTP-клиента: {e}"))?;

    let mut last_err = String::from("Не удалось скачать файл");

    for (url, expected_sha) in candidates {
        if cancel.is_cancelled() {
            return Err("Загрузка отменена".to_string());
        }

        let resp = match client.get(*url).send().await {
            Ok(r) if r.status().is_success() => r,
            Ok(r) => {
                last_err = format!("HTTP {}: {}", r.status(), url);
                continue;
            }
            Err(e) => {
                last_err = format!("Сетевая ошибка ({url}): {e}");
                continue;
            }
        };

        let total = resp.content_length().unwrap_or(0);
        let mut downloaded: u64 = 0;
        let mut hasher = Sha256::new();
        let mut out = File::create(dest_file)
            .map_err(|e| format!("Не удалось создать временный файл загрузки: {e}"))?;

        let mut stream = resp.bytes_stream();
        let mut last_emit: u64 = 0;
        let mut stream_ok = true;

        loop {
            tokio::select! {
                _ = cancel.cancelled() => {
                    drop(out);
                    let _ = fs::remove_file(dest_file);
                    return Err("Загрузка отменена пользователем".to_string());
                }
                chunk = stream.next() => {
                    match chunk {
                        Some(Ok(bytes)) => {
                            if let Err(e) = out.write_all(&bytes) {
                                stream_ok = false;
                                last_err = format!("Ошибка записи на диск: {e}");
                                break;
                            }
                            hasher.update(&bytes);
                            downloaded += bytes.len() as u64;
                            if downloaded - last_emit >= 262_144 || (total > 0 && downloaded >= total) {
                                last_emit = downloaded;
                                emit_progress(app, tool, downloaded, total, Some("downloading"));
                            }
                        }
                        Some(Err(e)) => {
                            stream_ok = false;
                            last_err = format!("Сбой потока загрузки: {e}");
                            break;
                        }
                        None => break,
                    }
                }
            }
        }

        drop(out);
        if !stream_ok {
            let _ = fs::remove_file(dest_file);
            continue;
        }

        emit_progress(app, tool, downloaded, total.max(downloaded), Some("verifying"));
        let actual_sha = hex::encode(hasher.finalize());
        if !actual_sha.eq_ignore_ascii_case(expected_sha) {
            let _ = fs::remove_file(dest_file);
            last_err = format!(
                "Контрольная сумма SHA-256 не совпала (ожидалось {expected_sha}, получено {actual_sha})"
            );
            continue;
        }

        return Ok(());
    }

    Err(last_err)
}

fn build_candidate_urls(
    source: &DownloadSource,
    github_repo: &str,
    mirror_tag: &str,
) -> Vec<(String, &'static str)> {
    let mut urls = Vec::new();
    let repo = github_repo.trim().trim_matches('/');
    let tag = mirror_tag.trim();
    if !repo.is_empty() && !tag.is_empty() {
        urls.push((
            format!("https://github.com/{repo}/releases/download/{tag}/{}", source.mirror_asset),
            source.sha256,
        ));
    }
    urls.push((source.url.to_string(), source.sha256));
    urls
}

fn extract_ffmpeg_zip(archive_path: &Path, dest_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dest_dir).map_err(|e| format!("Ошибка создания папки ffmpeg: {e}"))?;
    let file = File::open(archive_path).map_err(|e| format!("Не удалось открыть архив ffmpeg: {e}"))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| format!("Повреждённый ZIP архив ffmpeg: {e}"))?;

    let mut found_ffmpeg = false;
    let mut found_ffprobe = false;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| format!("Ошибка чтения ZIP: {e}"))?;
        let name = entry
            .name()
            .map_err(|e| format!("Ошибка имени ZIP: {e}"))?
            .replace('\\', "/");
        if name.ends_with("/ffmpeg.exe") || name == "ffmpeg.exe" {
            let mut out = File::create(dest_dir.join("ffmpeg.exe"))
                .map_err(|e| format!("Ошибка записи ffmpeg.exe: {e}"))?;
            io::copy(&mut entry, &mut out)
                .map_err(|e| format!("Ошибка распаковки ffmpeg.exe: {e}"))?;
            found_ffmpeg = true;
        } else if name.ends_with("/ffprobe.exe") || name == "ffprobe.exe" {
            let mut out = File::create(dest_dir.join("ffprobe.exe"))
                .map_err(|e| format!("Ошибка записи ffprobe.exe: {e}"))?;
            io::copy(&mut entry, &mut out)
                .map_err(|e| format!("Ошибка распаковки ffprobe.exe: {e}"))?;
            found_ffprobe = true;
        }
    }

    if !found_ffmpeg || !found_ffprobe {
        return Err("В архиве FFmpeg не найдены ffmpeg.exe или ffprobe.exe".to_string());
    }
    Ok(())
}

fn extract_ghostscript_conda(archive_path: &Path, dest_dir: &Path) -> Result<(), String> {
    if dest_dir.exists() {
        let _ = fs::remove_dir_all(dest_dir);
    }
    fs::create_dir_all(dest_dir).map_err(|e| format!("Ошибка создания папки ghostscript: {e}"))?;

    let file = File::open(archive_path).map_err(|e| format!("Не удалось открыть архив Ghostscript: {e}"))?;
    let mut zip = zip::ZipArchive::new(file)
        .map_err(|e| format!("Повреждённый архив Ghostscript: {e}"))?;

    let mut pkg_name: Option<String> = None;
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|e| format!("Ошибка чтения индекса .conda: {e}"))?;
        let name = entry
            .name()
            .map_err(|e| format!("Ошибка имени .conda: {e}"))?
            .to_string();
        if name.starts_with("pkg-") && name.ends_with(".tar.zst") {
            pkg_name = Some(name);
            break;
        }
    }

    let pkg_entry_name = pkg_name.ok_or_else(|| "Внутри архива Ghostscript отсутствует pkg-*.tar.zst".to_string())?;
    let entry = zip
        .by_name(&pkg_entry_name)
        .map_err(|e| format!("Ошибка открытия tar.zst внутри .conda: {e}"))?;

    let decoder = zstd::stream::read::Decoder::new(entry)
        .map_err(|e| format!("Ошибка инициализации zstd декодера: {e}"))?;
    let mut tar_archive = tar::Archive::new(decoder);
    tar_archive
        .unpack(dest_dir)
        .map_err(|e| format!("Ошибка распаковки Ghostscript: {e}"))?;

    if !dest_dir.join("Library").join("bin").join("gswin64c.exe").is_file() {
        return Err("После распаковки не найден gswin64c.exe".to_string());
    }
    Ok(())
}

fn extract_ort_nupkg(archive_path: &Path, dest_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dest_dir).map_err(|e| format!("Ошибка создания папки ONNX: {e}"))?;
    let file = File::open(archive_path).map_err(|e| format!("Не удалось открыть пакет ORT: {e}"))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| format!("Повреждённый пакет ORT: {e}"))?;

    let mut found_dll = false;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| format!("Ошибка чтения пакета ORT: {e}"))?;
        let name = entry
            .name()
            .map_err(|e| format!("Ошибка имени ORT: {e}"))?
            .replace('\\', "/");
        if name == "runtimes/win-x64/native/onnxruntime.dll" {
            let mut out = File::create(dest_dir.join("onnxruntime.dll"))
                .map_err(|e| format!("Ошибка записи onnxruntime.dll: {e}"))?;
            io::copy(&mut entry, &mut out)
                .map_err(|e| format!("Ошибка распаковки onnxruntime.dll: {e}"))?;
            found_dll = true;
        } else if name == "runtimes/win-x64/native/onnxruntime_providers_shared.dll" {
            let mut out = File::create(dest_dir.join("onnxruntime_providers_shared.dll"))
                .map_err(|e| format!("Ошибка записи providers DLL: {e}"))?;
            io::copy(&mut entry, &mut out)
                .map_err(|e| format!("Ошибка распаковки providers DLL: {e}"))?;
        }
    }

    if !found_dll {
        return Err("В пакете ONNX Runtime не найден onnxruntime.dll".to_string());
    }
    Ok(())
}

pub async fn download_dependency_tool(
    app: &AppHandle,
    state: &AppState,
    tool: &str,
) -> Result<(), String> {
    if is_tool_ready(tool) {
        return Ok(());
    }

    let cancel = CancellationToken::new();
    if let Ok(mut guard) = state.download_cancel_token.lock() {
        if let Some(prev) = guard.take() {
            prev.cancel();
        }
        *guard = Some(cancel.clone());
    }

    let (github_repo, mirror_tag) = state
        .settings
        .lock()
        .map(|s| (s.github_repo.clone(), s.mirror_release_tag.clone()))
        .unwrap_or_else(|_| ("peexthree/kitflow".to_string(), "deps-v1".to_string()));

    let dl_temp = temp_root_dir().join(format!("dl_{tool}_{}", std::process::id()));
    fs::create_dir_all(&dl_temp).map_err(|e| format!("Не удалось создать папку загрузки: {e}"))?;

    let result: Result<(), String> = match tool {
        "ffmpeg" => {
            let archive_path = dl_temp.join("ffmpeg.zip");
            let mut owned_candidates = Vec::new();
            for src in FFMPEG_SOURCES {
                owned_candidates.extend(build_candidate_urls(src, &github_repo, &mirror_tag));
            }
            let refs: Vec<(&str, &str)> = owned_candidates
                .iter()
                .map(|(u, h)| (u.as_str(), *h))
                .collect();

            download_with_sha256(app, tool, &refs, &archive_path, &cancel).await?;
            emit_progress(app, tool, 1, 1, Some("extracting"));

            let target_dir = runtime_dir().join("ffmpeg");
            let ap = archive_path.clone();
            let td = target_dir.clone();
            tokio::task::spawn_blocking(move || extract_ffmpeg_zip(&ap, &td))
                .await
                .map_err(|e| format!("Сбой задачи распаковки: {e}"))??;

            let mut manifest = load_manifest();
            manifest
                .file_hashes
                .insert("ffmpeg.exe".to_string(), compute_file_sha256(&ffmpeg_exe_path())?);
            manifest
                .file_hashes
                .insert("ffprobe.exe".to_string(), compute_file_sha256(&ffprobe_exe_path())?);
            save_manifest(&manifest)?;
            Ok(())
        }
        "ghostscript" => {
            let archive_path = dl_temp.join("ghostscript.conda");
            let owned = build_candidate_urls(&GHOSTSCRIPT_SOURCE, &github_repo, &mirror_tag);
            let refs: Vec<(&str, &str)> = owned.iter().map(|(u, h)| (u.as_str(), *h)).collect();

            download_with_sha256(app, tool, &refs, &archive_path, &cancel).await?;
            emit_progress(app, tool, 1, 1, Some("extracting"));

            let target_dir = runtime_dir().join("ghostscript");
            let ap = archive_path.clone();
            let td = target_dir.clone();
            tokio::task::spawn_blocking(move || extract_ghostscript_conda(&ap, &td))
                .await
                .map_err(|e| format!("Сбой задачи распаковки: {e}"))??;

            let mut manifest = load_manifest();
            manifest.file_hashes.insert(
                "gswin64c.exe".to_string(),
                compute_file_sha256(&ghostscript_exe_path())?,
            );
            save_manifest(&manifest)?;
            Ok(())
        }
        "onnx_bg" => {
            let onnx_dir = runtime_dir().join("onnx");
            fs::create_dir_all(&onnx_dir)
                .map_err(|e| format!("Ошибка создания папки onnx: {e}"))?;

            // 1. Download ONNX Runtime DLL package (if missing or invalid)
            let manifest_now = load_manifest();
            if !verify_recorded_file(&onnx_dll_path(), "onnxruntime.dll", &manifest_now) {
                let nupkg_path = dl_temp.join("onnxruntime.nupkg");
                let owned_dll = build_candidate_urls(&ORT_DLL_SOURCE, &github_repo, &mirror_tag);
                let refs_dll: Vec<(&str, &str)> =
                    owned_dll.iter().map(|(u, h)| (u.as_str(), *h)).collect();
                download_with_sha256(app, tool, &refs_dll, &nupkg_path, &cancel).await?;
                emit_progress(app, tool, 1, 1, Some("extracting"));

                let np = nupkg_path.clone();
                let od = onnx_dir.clone();
                tokio::task::spawn_blocking(move || extract_ort_nupkg(&np, &od))
                    .await
                    .map_err(|e| format!("Сбой распаковки ORT: {e}"))??;
            }

            // 2. Download IS-Net model (Apache 2.0) directly to temp then move
            if !verify_recorded_file(&onnx_model_path(), "isnet-general-use.onnx", &manifest_now) {
                let model_tmp = dl_temp.join("isnet-general-use.onnx");
                let owned_model =
                    build_candidate_urls(&ISNET_MODEL_SOURCE, &github_repo, &mirror_tag);
                let refs_model: Vec<(&str, &str)> =
                    owned_model.iter().map(|(u, h)| (u.as_str(), *h)).collect();
                download_with_sha256(app, tool, &refs_model, &model_tmp, &cancel).await?;
                let dest_model = onnx_model_path();
                if dest_model.exists() {
                    let _ = fs::remove_file(&dest_model);
                }
                fs::rename(&model_tmp, &dest_model).or_else(|_| {
                    fs::copy(&model_tmp, &dest_model).map(|_| ())
                }).map_err(|e| format!("Не удалось переместить ONNX модель: {e}"))?;
            }

            let mut manifest = load_manifest();
            manifest.file_hashes.insert(
                "isnet-general-use.onnx".to_string(),
                ISNET_MODEL_SOURCE.sha256.to_string(),
            );
            manifest.file_hashes.insert(
                "onnxruntime.dll".to_string(),
                compute_file_sha256(&onnx_dll_path())?,
            );
            save_manifest(&manifest)?;
            Ok(())
        }
        other => Err(format!("Неизвестный компонент: {other}")),
    };

    let _ = fs::remove_dir_all(&dl_temp);
    if let Ok(mut guard) = state.download_cancel_token.lock() {
        *guard = None;
    }

    result
}
