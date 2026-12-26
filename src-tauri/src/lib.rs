pub mod clipboard;
pub mod compactor;
pub mod config;
pub mod encoding;
pub mod exporter;
pub mod scanner;
pub mod secrets;
pub mod single_instance;

use compactor::{compact_content, CompactMode};
use config::{AppConfig, FilterPreset};
use exporter::{ExportFileEntry, ExportFormat, ExportRequest, ExportStats};
use scanner::{ScanOptions, ScanResult};
use secrets::SecretFinding;
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewResult {
    pub raw_content: String,
    pub compacted_content: String,
    pub raw_chars: usize,
    pub compacted_chars: usize,
    pub raw_lines: usize,
    pub compacted_lines: usize,
    pub saved_percent: i32,
    pub truncated: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenEstimateResult {
    pub raw_bytes: u64,
    pub compacted_bytes: u64,
    pub raw_tokens: usize,
    pub compacted_tokens: usize,
    pub saved_percent: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterDirsResult {
    pub dirs: Vec<String>,
    pub ignored_count: usize,
}

fn count_lines(s: &str) -> usize {
    if s.is_empty() {
        0
    } else {
        s.lines().count()
    }
}

fn compute_saved_percent(raw_len: usize, compacted_len: usize) -> i32 {
    if raw_len == 0 || compacted_len >= raw_len {
        return 0;
    }
    let diff = raw_len - compacted_len;
    ((diff as f64 / raw_len as f64) * 100.0).round() as i32
}

#[tauri::command]
async fn scan_sources(
    roots: Vec<String>,
    respect_gitignore: bool,
    max_file_size_kb: u64,
    active_preset: Option<FilterPreset>,
    extra_exclude_dirs: Option<Vec<String>>,
    extra_extensions: Option<Vec<String>>,
) -> Result<ScanResult, String> {
    let options = ScanOptions {
        respect_gitignore,
        max_file_size_kb,
        exclude_output_path: None,
        active_preset: active_preset.unwrap_or_default(),
        extra_exclude_dirs: extra_exclude_dirs.unwrap_or_default(),
        extra_extensions: extra_extensions.unwrap_or_default(),
    };
    tauri::async_runtime::spawn_blocking(move || scanner::scan_directories(&roots, &options))
        .await
        .map_err(|e| format!("ERR_TASK_SCAN: {e}"))
}

#[tauri::command]
async fn scan_secrets(files: Vec<ExportFileEntry>) -> Result<Vec<SecretFinding>, String> {
    tauri::async_runtime::spawn_blocking(move || secrets::scan_files_for_secrets(&files))
        .await
        .map_err(|e| format!("ERR_TASK_SECRETS: {e}"))
}

#[tauri::command]
fn load_app_config() -> AppConfig {
    config::load_app_config()
}

#[tauri::command]
fn save_app_config(config: AppConfig) -> Result<(), String> {
    config::save_app_config(&config)
}

#[tauri::command]
fn reset_app_config() -> Result<AppConfig, String> {
    let defaults = AppConfig::default();
    config::save_app_config(&defaults)?;
    Ok(defaults)
}

#[tauri::command]
async fn read_file_preview(
    path: String,
    display_path: Option<String>,
    compact_mode: Option<CompactMode>,
    max_chars: Option<usize>,
) -> Result<PreviewResult, String> {
    let limit = max_chars.unwrap_or(200_000);
    let mode = compact_mode.unwrap_or(CompactMode::Raw);
    let label_path = display_path.unwrap_or_else(|| path.clone());

    tauri::async_runtime::spawn_blocking(move || {
        let full_raw = encoding::read_text_file(Path::new(&path))?;
        let full_compacted = compact_content(&full_raw, &label_path, mode);

        let raw_chars = full_raw.chars().count();
        let compacted_chars = full_compacted.chars().count();
        let raw_lines = count_lines(&full_raw);
        let compacted_lines = count_lines(&full_compacted);
        let saved_percent = compute_saved_percent(raw_chars, compacted_chars);

        let truncated = raw_chars > limit || compacted_chars > limit;
        let raw_content = if raw_chars > limit {
            full_raw.chars().take(limit).collect()
        } else {
            full_raw
        };
        let compacted_content = if compacted_chars > limit {
            full_compacted.chars().take(limit).collect()
        } else {
            full_compacted
        };

        Ok(PreviewResult {
            raw_content,
            compacted_content,
            raw_chars,
            compacted_chars,
            raw_lines,
            compacted_lines,
            saved_percent,
            truncated,
        })
    })
    .await
    .map_err(|e| format!("ERR_TASK_PREVIEW: {e}"))?
}

#[tauri::command]
async fn estimate_bundle_tokens(
    files: Vec<ExportFileEntry>,
    compact_mode: CompactMode,
) -> Result<TokenEstimateResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut raw_chars = 0usize;
        let mut compacted_chars = 0usize;
        let mut raw_bytes = 0u64;
        let mut compacted_bytes = 0u64;

        for entry in &files {
            if let Ok(raw) = encoding::read_text_file(Path::new(&entry.full_path)) {
                raw_bytes += raw.len() as u64;
                raw_chars += raw.chars().count();

                if compact_mode == CompactMode::Raw {
                    compacted_bytes += raw.len() as u64;
                    compacted_chars += raw.chars().count();
                } else {
                    let compacted = compact_content(&raw, &entry.display_path, compact_mode);
                    compacted_bytes += compacted.len() as u64;
                    compacted_chars += compacted.chars().count();
                }
            }
        }

        let raw_tokens = (raw_chars + 2) / 4;
        let compacted_tokens = (compacted_chars + 2) / 4;
        let saved_percent = compute_saved_percent(raw_chars, compacted_chars);

        TokenEstimateResult {
            raw_bytes,
            compacted_bytes,
            raw_tokens,
            compacted_tokens,
            saved_percent,
        }
    })
    .await
    .map_err(|e| format!("ERR_TASK_ESTIMATE: {e}"))
}

#[tauri::command]
async fn export_to_file(
    request: ExportRequest,
    output_path: String,
) -> Result<ExportStats, String> {
    tauri::async_runtime::spawn_blocking(move || {
        exporter::export_bundle_to_file(&request, &output_path)
    })
    .await
    .map_err(|e| format!("ERR_TASK_EXPORT: {e}"))?
}

#[tauri::command]
async fn copy_bundle_to_clipboard(request: ExportRequest) -> Result<ExportStats, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (text, stats) = exporter::render_bundle_to_string(&request)?;
        clipboard::copy_text_to_clipboard(&text)?;
        Ok(stats)
    })
    .await
    .map_err(|e| format!("ERR_TASK_CLIPBOARD: {e}"))?
}

#[tauri::command]
fn suggest_output_path(roots: Vec<String>, format: ExportFormat) -> String {
    exporter::suggest_default_output_path(&roots, format)
}

#[tauri::command]
async fn filter_directories(paths: Vec<String>) -> Result<FilterDirsResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut dirs = Vec::new();
        let mut ignored_count = 0usize;
        for raw in paths {
            let norm = scanner::normalize_path_str(&raw);
            if Path::new(&norm).is_dir() {
                dirs.push(norm);
            } else {
                ignored_count += 1;
            }
        }
        FilterDirsResult {
            dirs,
            ignored_count,
        }
    })
    .await
    .map_err(|e| format!("ERR_TASK_DIRS: {e}"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            scan_sources,
            scan_secrets,
            load_app_config,
            save_app_config,
            reset_app_config,
            read_file_preview,
            estimate_bundle_tokens,
            export_to_file,
            copy_bundle_to_clipboard,
            suggest_output_path,
            filter_directories,
        ])
        .run(tauri::generate_context!())
        .expect("Lỗi khởi chạy ứng dụng VelCtx");
}
