use serde::Deserialize;
use std::fs;
use std::path::Path;
use tauri::AppHandle;
use tokio_util::sync::CancellationToken;

use crate::downloader::{ffmpeg_exe_path, ffprobe_exe_path};
use crate::modules::{emit_job_progress, file_name_of, file_size, BatchTracker};
use crate::paths::{
    hidden_tokio_command, run_cancellable_command, unique_output_path, TempDirGuard,
};
use crate::state::{AppState, JobResult};

#[derive(Debug, Deserialize)]
struct ProbeFormat {
    duration: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ProbeStream {
    codec_type: Option<String>,
    codec_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ProbeOutput {
    format: Option<ProbeFormat>,
    streams: Option<Vec<ProbeStream>>,
}

struct VideoInfo {
    duration_sec: f64,
    video_codec: Option<String>,
    audio_codec: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TwoPassPlan {
    pub total_kbps: u32,
    pub audio_kbps: u32,
    pub video_kbps: u32,
    pub target_height: Option<u32>,
}

pub fn compute_two_pass_plan(
    target_mb: f64,
    duration_sec: f64,
    has_audio: bool,
) -> Result<TwoPassPlan, String> {
    if duration_sec <= 0.05 {
        return Err("Не удалось определить длительность видео".to_string());
    }
    let total_kbps = (target_mb * 8192.0 / duration_sec) * 0.92;
    let audio_kbps_f = if !has_audio {
        0.0
    } else if total_kbps < 400.0 {
        64.0
    } else {
        96.0
    };
    let video_kbps_f = total_kbps - audio_kbps_f;

    if video_kbps_f < 80.0 {
        return Err(format!(
            "Видео слишком длинное для сжатия до {:.1} МБ",
            target_mb
        ));
    }

    let target_height = if video_kbps_f < 130.0 {
        Some(360)
    } else if video_kbps_f < 200.0 {
        Some(480)
    } else {
        None
    };

    Ok(TwoPassPlan {
        total_kbps: total_kbps.floor().max(80.0) as u32,
        audio_kbps: audio_kbps_f as u32,
        video_kbps: video_kbps_f.floor() as u32,
        target_height,
    })
}

async fn probe_video(
    path: &Path,
    state: &AppState,
    cancel: &CancellationToken,
) -> Result<VideoInfo, String> {
    let ffprobe = ffprobe_exe_path();
    if !ffprobe.is_file() {
        return Err("Утилита ffprobe.exe не найдена".to_string());
    }

    let mut cmd = hidden_tokio_command(&ffprobe);
    cmd.arg("-v")
        .arg("error")
        .arg("-show_entries")
        .arg("format=duration:stream=codec_type,codec_name")
        .arg("-of")
        .arg("json")
        .arg(path);

    let (code, stdout, stderr) = run_cancellable_command(cmd, state, cancel).await?;
    if code != 0 {
        let msg = stderr.lines().last().unwrap_or("ошибка ffprobe");
        return Err(format!("Не удалось проанализировать видео: {msg}"));
    }

    let parsed: ProbeOutput = serde_json::from_str(&stdout)
        .map_err(|e| format!("Ошибка разбора данных ffprobe: {e}"))?;

    let duration_sec = parsed
        .format
        .and_then(|f| f.duration)
        .and_then(|s| s.trim().parse::<f64>().ok())
        .unwrap_or(0.0);

    let mut video_codec = None;
    let mut audio_codec = None;
    if let Some(streams) = parsed.streams {
        for s in streams {
            match s.codec_type.as_deref() {
                Some("video") if video_codec.is_none() => video_codec = s.codec_name,
                Some("audio") if audio_codec.is_none() => audio_codec = s.codec_name,
                _ => {}
            }
        }
    }

    if video_codec.is_none() {
        return Err("В файле не обнаружена видеодорожка".to_string());
    }

    Ok(VideoInfo {
        duration_sec,
        video_codec,
        audio_codec,
    })
}

pub async fn run_video_compress(
    app: &AppHandle,
    state: &AppState,
    paths: Vec<String>,
    target_mb: f64,
    custom_output_dir: Option<String>,
) -> Result<JobResult, String> {
    let ffmpeg = ffmpeg_exe_path();
    if !ffmpeg.is_file() {
        return Err("Движок FFmpeg не загружен".to_string());
    }

    let cancel = state.start_new_job_token();
    let total = paths.len();
    let mut tracker = BatchTracker::new(total);
    let target_bytes = ((target_mb.max(0.5)) * 1024.0 * 1024.0) as u64;
    let mut notices = Vec::new();

    for (idx, raw) in paths.iter().enumerate() {
        if cancel.is_cancelled() {
            tracker.cancelled = true;
            break;
        }
        let src = Path::new(raw);
        let name = file_name_of(src);
        emit_job_progress(app, idx, total, &name, Some("probing"));
        let in_bytes = file_size(src);

        let suffix = if (target_mb.fract()).abs() < 0.01 {
            format!("_{}mb", target_mb as u64)
        } else {
            format!("_{:.1}mb", target_mb)
        };

        let out_path = match unique_output_path(src, &suffix, Some("mp4"), custom_output_dir.as_deref()) {
            Ok(p) => p,
            Err(e) => {
                tracker.record_skip(src, e);
                continue;
            }
        };

        let info = match probe_video(src, state, &cancel).await {
            Ok(i) => i,
            Err(e) => {
                if cancel.is_cancelled() {
                    tracker.cancelled = true;
                    break;
                }
                tracker.record_skip(src, e);
                continue;
            }
        };

        if in_bytes > 0
            && in_bytes <= target_bytes
            && info.video_codec.as_deref() == Some("h264")
        {
            notices.push(format!(
                "{name} уже меньше {:.1} МБ ({:.2} МБ) — сохранено без потери качества",
                target_mb,
                in_bytes as f64 / (1024.0 * 1024.0)
            ));
            if let Err(e) = fs::copy(src, &out_path) {
                tracker.record_skip(src, format!("Не удалось скопировать видео: {e}"));
                continue;
            }
            tracker.record_success(in_bytes, &out_path);
            emit_job_progress(app, idx + 1, total, &name, Some("done"));
            continue;
        }

        let has_audio = info.audio_codec.is_some();
        let plan = match compute_two_pass_plan(target_mb, info.duration_sec, has_audio) {
            Ok(p) => p,
            Err(reason) => {
                tracker.record_skip(src, reason);
                continue;
            }
        };

        let tmp = match TempDirGuard::new("ffmpeg_2pass") {
            Ok(t) => t,
            Err(e) => {
                tracker.record_skip(src, e);
                continue;
            }
        };
        let passlog = tmp.path.join("ffmpeg2pass");

        let vf_filter = match plan.target_height {
            Some(h) => format!("scale=-2:'min({h},ih)'"),
            None => "scale=trunc(iw/2)*2:trunc(ih/2)*2".to_string(),
        };

        emit_job_progress(app, idx, total, &name, Some("pass1"));
        let mut pass1 = hidden_tokio_command(&ffmpeg);
        pass1
            .arg("-y")
            .arg("-i")
            .arg(src)
            .arg("-vf")
            .arg(&vf_filter)
            .arg("-c:v")
            .arg("libx264")
            .arg("-b:v")
            .arg(format!("{}k", plan.video_kbps))
            .arg("-pix_fmt")
            .arg("yuv420p")
            .arg("-pass")
            .arg("1")
            .arg("-passlogfile")
            .arg(&passlog)
            .arg("-an")
            .arg("-f")
            .arg("mp4")
            .arg("NUL");

        match run_cancellable_command(pass1, state, &cancel).await {
            Ok((0, _, _)) => {}
            Ok((_, _, stderr)) => {
                let msg = stderr.lines().last().unwrap_or("ошибка 1-го прохода FFmpeg");
                tracker.record_skip(src, format!("FFmpeg (pass 1): {msg}"));
                continue;
            }
            Err(e) => {
                if cancel.is_cancelled() {
                    tracker.cancelled = true;
                    break;
                }
                tracker.record_skip(src, e);
                continue;
            }
        }

        emit_job_progress(app, idx, total, &name, Some("pass2"));
        let mut pass2 = hidden_tokio_command(&ffmpeg);
        pass2
            .arg("-y")
            .arg("-i")
            .arg(src)
            .arg("-vf")
            .arg(&vf_filter)
            .arg("-c:v")
            .arg("libx264")
            .arg("-b:v")
            .arg(format!("{}k", plan.video_kbps))
            .arg("-pix_fmt")
            .arg("yuv420p")
            .arg("-pass")
            .arg("2")
            .arg("-passlogfile")
            .arg(&passlog);

        if has_audio {
            pass2
                .arg("-c:a")
                .arg("aac")
                .arg("-b:a")
                .arg(format!("{}k", plan.audio_kbps));
        } else {
            pass2.arg("-an");
        }

        pass2.arg("-movflags").arg("+faststart").arg(&out_path);

        match run_cancellable_command(pass2, state, &cancel).await {
            Ok((0, _, _)) if out_path.is_file() => {
                tracker.record_success(in_bytes, &out_path);
            }
            Ok((_, _, stderr)) => {
                let _ = fs::remove_file(&out_path);
                let msg = stderr.lines().last().unwrap_or("ошибка 2-го прохода FFmpeg");
                tracker.record_skip(src, format!("FFmpeg (pass 2): {msg}"));
            }
            Err(e) => {
                let _ = fs::remove_file(&out_path);
                if cancel.is_cancelled() {
                    tracker.cancelled = true;
                    break;
                }
                tracker.record_skip(src, e);
            }
        }

        emit_job_progress(app, idx + 1, total, &name, Some("done"));
    }

    if !notices.is_empty() {
        tracker.notice = Some(notices.join(" • "));
    }
    state.clear_job_token();
    Ok(tracker.finish(state))
}

pub async fn run_video_to_mp3(
    app: &AppHandle,
    state: &AppState,
    paths: Vec<String>,
    custom_output_dir: Option<String>,
) -> Result<JobResult, String> {
    let ffmpeg = ffmpeg_exe_path();
    if !ffmpeg.is_file() {
        return Err("Движок FFmpeg не загружен".to_string());
    }

    let cancel = state.start_new_job_token();
    let total = paths.len();
    let mut tracker = BatchTracker::new(total);

    for (idx, raw) in paths.iter().enumerate() {
        if cancel.is_cancelled() {
            tracker.cancelled = true;
            break;
        }
        let src = Path::new(raw);
        let name = file_name_of(src);
        emit_job_progress(app, idx, total, &name, Some("mp3"));
        let in_bytes = file_size(src);

        let out_path = match unique_output_path(src, "", Some("mp3"), custom_output_dir.as_deref()) {
            Ok(p) => p,
            Err(e) => {
                tracker.record_skip(src, e);
                continue;
            }
        };

        let mut cmd = hidden_tokio_command(&ffmpeg);
        cmd.arg("-y")
            .arg("-i")
            .arg(src)
            .arg("-vn")
            .arg("-c:a")
            .arg("libmp3lame")
            .arg("-b:a")
            .arg("192k")
            .arg(&out_path);

        match run_cancellable_command(cmd, state, &cancel).await {
            Ok((0, _, _)) if out_path.is_file() => tracker.record_success(in_bytes, &out_path),
            Ok((_, _, stderr)) => {
                let _ = fs::remove_file(&out_path);
                let msg = stderr.lines().last().unwrap_or("нет аудиодорожки или сбой кодека");
                tracker.record_skip(src, format!("Не удалось извлечь MP3: {msg}"));
            }
            Err(e) => {
                let _ = fs::remove_file(&out_path);
                if cancel.is_cancelled() {
                    tracker.cancelled = true;
                    break;
                }
                tracker.record_skip(src, e);
            }
        }
        emit_job_progress(app, idx + 1, total, &name, Some("mp3"));
    }

    state.clear_job_token();
    Ok(tracker.finish(state))
}

pub async fn run_video_to_gif(
    app: &AppHandle,
    state: &AppState,
    path: String,
    custom_output_dir: Option<String>,
) -> Result<JobResult, String> {
    let ffmpeg = ffmpeg_exe_path();
    if !ffmpeg.is_file() {
        return Err("Движок FFmpeg не загружен".to_string());
    }

    let cancel = state.start_new_job_token();
    let src = Path::new(&path);
    let name = file_name_of(src);
    let in_bytes = file_size(src);
    let mut tracker = BatchTracker::new(1);

    emit_job_progress(app, 0, 1, &name, Some("gif"));

    let out_path = unique_output_path(src, "", Some("gif"), custom_output_dir.as_deref())?;
    let mut cmd = hidden_tokio_command(&ffmpeg);
    cmd.arg("-y")
        .arg("-i")
        .arg(src)
        .arg("-vf")
        .arg("fps=15,scale='min(640,iw)':-1:flags=lanczos,split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse")
        .arg("-loop")
        .arg("0")
        .arg(&out_path);

    match run_cancellable_command(cmd, state, &cancel).await {
        Ok((0, _, _)) if out_path.is_file() => tracker.record_success(in_bytes, &out_path),
        Ok((_, _, stderr)) => {
            let _ = fs::remove_file(&out_path);
            let msg = stderr.lines().last().unwrap_or("ошибка генерации GIF");
            tracker.record_skip(src, format!("FFmpeg GIF: {msg}"));
        }
        Err(e) => {
            let _ = fs::remove_file(&out_path);
            if cancel.is_cancelled() {
                tracker.cancelled = true;
            } else {
                tracker.record_skip(src, e);
            }
        }
    }

    emit_job_progress(app, 1, 1, &name, Some("gif"));
    state.clear_job_token();
    Ok(tracker.finish(state))
}

pub async fn run_video_to_mp4(
    app: &AppHandle,
    state: &AppState,
    paths: Vec<String>,
    custom_output_dir: Option<String>,
) -> Result<JobResult, String> {
    let ffmpeg = ffmpeg_exe_path();
    if !ffmpeg.is_file() {
        return Err("Движок FFmpeg не загружен".to_string());
    }

    let cancel = state.start_new_job_token();
    let total = paths.len();
    let mut tracker = BatchTracker::new(total);

    for (idx, raw) in paths.iter().enumerate() {
        if cancel.is_cancelled() {
            tracker.cancelled = true;
            break;
        }
        let src = Path::new(raw);
        let name = file_name_of(src);
        emit_job_progress(app, idx, total, &name, Some("mp4"));
        let in_bytes = file_size(src);

        let src_ext = src
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        let suffix = if src_ext == "mp4" { "_compat" } else { "" };

        let out_path = match unique_output_path(src, suffix, Some("mp4"), custom_output_dir.as_deref()) {
            Ok(p) => p,
            Err(e) => {
                tracker.record_skip(src, e);
                continue;
            }
        };

        let info = match probe_video(src, state, &cancel).await {
            Ok(i) => i,
            Err(e) => {
                if cancel.is_cancelled() {
                    tracker.cancelled = true;
                    break;
                }
                tracker.record_skip(src, e);
                continue;
            }
        };

        let can_remux = info.video_codec.as_deref() == Some("h264")
            && matches!(info.audio_codec.as_deref(), None | Some("aac"));

        let mut cmd = hidden_tokio_command(&ffmpeg);
        cmd.arg("-y").arg("-i").arg(src);
        if can_remux {
            cmd.arg("-c").arg("copy");
        } else {
            cmd.arg("-vf")
                .arg("scale=trunc(iw/2)*2:trunc(ih/2)*2")
                .arg("-c:v")
                .arg("libx264")
                .arg("-crf")
                .arg("21")
                .arg("-preset")
                .arg("medium")
                .arg("-pix_fmt")
                .arg("yuv420p");
            if info.audio_codec.is_some() {
                cmd.arg("-c:a").arg("aac").arg("-b:a").arg("160k");
            } else {
                cmd.arg("-an");
            }
        }
        cmd.arg("-movflags").arg("+faststart").arg(&out_path);

        match run_cancellable_command(cmd, state, &cancel).await {
            Ok((0, _, _)) if out_path.is_file() => tracker.record_success(in_bytes, &out_path),
            Ok((_, _, stderr)) => {
                let _ = fs::remove_file(&out_path);
                let msg = stderr.lines().last().unwrap_or("ошибка конвертации в MP4");
                tracker.record_skip(src, format!("FFmpeg MP4: {msg}"));
            }
            Err(e) => {
                let _ = fs::remove_file(&out_path);
                if cancel.is_cancelled() {
                    tracker.cancelled = true;
                    break;
                }
                tracker.record_skip(src, e);
            }
        }

        emit_job_progress(app, idx + 1, total, &name, Some("mp4"));
    }

    state.clear_job_token();
    Ok(tracker.finish(state))
}

pub async fn run_video_mute(
    app: &AppHandle,
    state: &AppState,
    paths: Vec<String>,
    custom_output_dir: Option<String>,
) -> Result<JobResult, String> {
    let ffmpeg = ffmpeg_exe_path();
    if !ffmpeg.is_file() {
        return Err("Движок FFmpeg не загружен".to_string());
    }

    let cancel = state.start_new_job_token();
    let total = paths.len();
    let mut tracker = BatchTracker::new(total);

    for (idx, raw) in paths.iter().enumerate() {
        if cancel.is_cancelled() {
            tracker.cancelled = true;
            break;
        }
        let src = Path::new(raw);
        let name = file_name_of(src);
        emit_job_progress(app, idx, total, &name, Some("muting"));
        let in_bytes = file_size(src);

        let out_path = match unique_output_path(src, "_mute", None, custom_output_dir.as_deref()) {
            Ok(p) => p,
            Err(e) => {
                tracker.record_skip(src, e);
                continue;
            }
        };

        let mut cmd = hidden_tokio_command(&ffmpeg);
        cmd.arg("-y")
            .arg("-i")
            .arg(src)
            .arg("-c:v")
            .arg("copy")
            .arg("-an")
            .arg(&out_path);

        match run_cancellable_command(cmd, state, &cancel).await {
            Ok((0, _, _)) if out_path.is_file() => tracker.record_success(in_bytes, &out_path),
            Ok((_, _, stderr)) => {
                let _ = fs::remove_file(&out_path);
                let msg = stderr.lines().last().unwrap_or("ошибка удаления звука");
                tracker.record_skip(src, format!("FFmpeg mute: {msg}"));
            }
            Err(e) => {
                let _ = fs::remove_file(&out_path);
                if cancel.is_cancelled() {
                    tracker.cancelled = true;
                    break;
                }
                tracker.record_skip(src, e);
            }
        }
        emit_job_progress(app, idx + 1, total, &name, Some("muting"));
    }

    state.clear_job_token();
    Ok(tracker.finish(state))
}

pub async fn run_video_trim(
    app: &AppHandle,
    state: &AppState,
    path: String,
    start_sec: String,
    end_sec: String,
    custom_output_dir: Option<String>,
) -> Result<JobResult, String> {
    let ffmpeg = ffmpeg_exe_path();
    if !ffmpeg.is_file() {
        return Err("Движок FFmpeg не загружен".to_string());
    }

    let start_clean = start_sec.trim().to_string();
    let end_clean = end_sec.trim().to_string();
    if start_clean.is_empty() && end_clean.is_empty() {
        return Err("Укажите начало или конец обрезки".to_string());
    }

    let cancel = state.start_new_job_token();
    let src = Path::new(&path);
    let name = file_name_of(src);
    let in_bytes = file_size(src);
    let mut tracker = BatchTracker::new(1);

    emit_job_progress(app, 0, 1, &name, Some("trimming"));

    let out_path = unique_output_path(src, "_trim", None, custom_output_dir.as_deref())?;
    let mut cmd = hidden_tokio_command(&ffmpeg);
    cmd.arg("-y");
    if !start_clean.is_empty() {
        cmd.arg("-ss").arg(&start_clean);
    }
    cmd.arg("-i").arg(src);
    if !end_clean.is_empty() {
        cmd.arg("-to").arg(&end_clean);
    }
    cmd.arg("-c").arg("copy").arg("-avoid_negative_ts").arg("make_zero").arg(&out_path);

    match run_cancellable_command(cmd, state, &cancel).await {
        Ok((0, _, _)) if out_path.is_file() => tracker.record_success(in_bytes, &out_path),
        Ok((_, _, stderr)) => {
            let _ = fs::remove_file(&out_path);
            let msg = stderr.lines().last().unwrap_or("ошибка обрезки видео");
            tracker.record_skip(src, format!("FFmpeg trim: {msg}"));
        }
        Err(e) => {
            let _ = fs::remove_file(&out_path);
            if cancel.is_cancelled() {
                tracker.cancelled = true;
            } else {
                tracker.record_skip(src, e);
            }
        }
    }

    emit_job_progress(app, 1, 1, &name, Some("trimming"));
    state.clear_job_token();
    Ok(tracker.finish(state))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_pass_bitrate_math_matches_spec() {
        // 80 MB video of 60 sec compressed to 10 MB
        let plan = compute_two_pass_plan(10.0, 60.0, true).unwrap();
        // total_kbps = (10 * 8192 / 60) * 0.92 = 1256.1 -> audio 96, video ~1160
        assert_eq!(plan.audio_kbps, 96);
        assert!(plan.video_kbps > 1100 && plan.video_kbps < 1200);
        assert_eq!(plan.target_height, None);

        // Hard limit: 10 MB for 300 sec -> total_kbps ~251 -> audio 64, video ~187 -> 480p
        let hard = compute_two_pass_plan(10.0, 300.0, true).unwrap();
        assert_eq!(hard.audio_kbps, 64);
        assert_eq!(hard.target_height, Some(480));

        // Too long: 5 MB for 600 sec -> total_kbps ~62.8 -> error
        let err = compute_two_pass_plan(5.0, 600.0, true).unwrap_err();
        assert!(err.contains("слишком длинное"));
    }
}
