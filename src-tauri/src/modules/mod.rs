pub mod bg_remove;
pub mod converter;
pub mod ocr;
pub mod office;
pub mod pdf;
pub mod video;

use std::fs;
use std::path::Path;
use tauri::{AppHandle, Emitter};

use crate::state::{AppState, JobProgressPayload, JobResult, SkippedFile};

pub fn emit_job_progress(
    app: &AppHandle,
    current: usize,
    total: usize,
    file_name: &str,
    stage: Option<&str>,
) {
    let percent = if total == 0 {
        0
    } else {
        ((current as f64 / total as f64) * 100.0).round().clamp(0.0, 100.0) as u32
    };
    let _ = app.emit(
        "job-progress",
        JobProgressPayload {
            current,
            total,
            percent,
            file_name: file_name.to_string(),
            stage: stage.map(|s| s.to_string()),
        },
    );
}

pub fn file_name_of(path: &Path) -> String {
    path.file_name()
        .and_then(|s| s.to_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string())
}

pub fn file_size(path: &Path) -> u64 {
    fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

pub fn dir_or_file_size(path: &Path) -> u64 {
    if path.is_file() {
        return file_size(path);
    }
    if let Ok(entries) = fs::read_dir(path) {
        return entries
            .flatten()
            .map(|e| dir_or_file_size(&e.path()))
            .sum();
    }
    0
}

pub struct BatchTracker {
    pub total_count: usize,
    pub output_paths: Vec<String>,
    pub skipped_files: Vec<SkippedFile>,
    pub total_input_bytes: u64,
    pub total_output_bytes: u64,
    pub processed_count: usize,
    pub cancelled: bool,
    pub notice: Option<String>,
}

impl BatchTracker {
    pub fn new(total_count: usize) -> Self {
        Self {
            total_count,
            output_paths: Vec::new(),
            skipped_files: Vec::new(),
            total_input_bytes: 0,
            total_output_bytes: 0,
            processed_count: 0,
            cancelled: false,
            notice: None,
        }
    }

    pub fn record_success(&mut self, input_bytes: u64, out_path: &Path) {
        let out_bytes = dir_or_file_size(out_path);
        self.total_input_bytes = self.total_input_bytes.saturating_add(input_bytes);
        self.total_output_bytes = self.total_output_bytes.saturating_add(out_bytes);
        self.output_paths.push(out_path.to_string_lossy().to_string());
        self.processed_count += 1;
    }

    pub fn record_skip(&mut self, path: &Path, reason: String) {
        self.skipped_files.push(SkippedFile {
            path: path.to_string_lossy().to_string(),
            file_name: file_name_of(path),
            reason,
        });
    }

    pub fn finish(self, state: &AppState) -> JobResult {
        let bytes_saved = self.total_input_bytes as i64 - self.total_output_bytes as i64;
        if !self.cancelled {
            crate::stats::record_job_completion(state, self.processed_count, bytes_saved);
        }
        JobResult {
            output_paths: self.output_paths,
            processed_count: self.processed_count,
            total_count: self.total_count,
            total_input_bytes: self.total_input_bytes,
            total_output_bytes: self.total_output_bytes,
            bytes_saved,
            skipped_files: self.skipped_files,
            cancelled: self.cancelled,
            notice: self.notice,
        }
    }
}
