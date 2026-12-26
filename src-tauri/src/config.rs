use crate::compactor::CompactMode;
use crate::exporter::ExportFormat;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterPreset {
    #[default]
    All,
    Web,
    Aspnet,
    RustTauri,
    FlutterDart,
}

impl FilterPreset {
    pub fn extensions(self) -> Option<&'static [&'static str]> {
        match self {
            FilterPreset::All => None,
            FilterPreset::Web => Some(&[
                "html", "css", "scss", "js", "ts", "php", "sql", "json", "md",
            ]),
            FilterPreset::Aspnet => Some(&[
                "cs", "aspx", "ascx", "master", "cshtml", "csproj", "sln", "sql", "js", "css",
                "json",
            ]),
            FilterPreset::RustTauri => Some(&["rs", "toml", "html", "css", "js", "json", "md"]),
            FilterPreset::FlutterDart => Some(&["dart", "yaml", "yml", "json", "gradle", "md"]),
        }
    }

    pub fn special_names(self) -> &'static [&'static str] {
        match self {
            FilterPreset::All => &[
                "dockerfile",
                "makefile",
                ".htaccess",
                "procfile",
                ".gitignore",
            ],
            FilterPreset::Web => &[".htaccess"],
            FilterPreset::Aspnet | FilterPreset::RustTauri | FilterPreset::FlutterDart => &[],
        }
    }
}

fn default_language() -> String {
    "vi".to_owned()
}

pub fn normalize_language(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "en" => "en".to_owned(),
        _ => "vi".to_owned(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppConfig {
    #[serde(default = "default_language")]
    pub language: String,
    pub default_format: ExportFormat,
    pub compact_mode: CompactMode,
    pub respect_gitignore: bool,
    pub line_numbers: bool,
    pub include_binary_in_tree: bool,
    pub secret_guard_enabled: bool,
    pub max_file_kb: u64,
    pub extra_exclude_dirs: Vec<String>,
    pub extra_extensions: Vec<String>,
    pub active_preset: FilterPreset,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            language: default_language(),
            default_format: ExportFormat::Txt,
            compact_mode: CompactMode::Basic,
            respect_gitignore: true,
            line_numbers: false,
            include_binary_in_tree: false,
            secret_guard_enabled: true,
            max_file_kb: 500,
            extra_exclude_dirs: Vec::new(),
            extra_extensions: Vec::new(),
            active_preset: FilterPreset::All,
        }
    }
}

impl AppConfig {
    pub fn sanitized(mut self) -> Self {
        self.language = normalize_language(&self.language);
        self.max_file_kb = self.max_file_kb.clamp(1, 50_000);
        self.extra_exclude_dirs = normalize_list(&self.extra_exclude_dirs, false);
        self.extra_extensions = normalize_list(&self.extra_extensions, true);
        self
    }
}

fn normalize_list(items: &[String], strip_dot: bool) -> Vec<String> {
    let mut out = Vec::new();
    for raw in items {
        let mut s = raw.trim().to_ascii_lowercase();
        if strip_dot {
            s = s.trim_start_matches('.').to_owned();
        }
        if !s.is_empty() && !out.contains(&s) {
            out.push(s);
        }
    }
    out
}

pub fn default_config_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join("VelCtx").join("config.json"))
}

pub fn load_config_from_path(path: &Path) -> AppConfig {
    let Ok(raw) = fs::read_to_string(path) else {
        return AppConfig::default();
    };
    serde_json::from_str::<AppConfig>(&raw)
        .map(AppConfig::sanitized)
        .unwrap_or_default()
}

pub fn save_config_to_path(path: &Path, config: &AppConfig) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("ERR_CONFIG_DIR: {e}"))?;
    }
    let clean = config.clone().sanitized();
    let json =
        serde_json::to_string_pretty(&clean).map_err(|e| format!("ERR_CONFIG_SERIALIZE: {e}"))?;
    fs::write(path, json).map_err(|e| format!("ERR_CONFIG_WRITE: {e}"))
}

pub fn load_app_config() -> AppConfig {
    match default_config_path() {
        Some(path) => load_config_from_path(&path),
        None => AppConfig::default(),
    }
}

pub fn save_app_config(config: &AppConfig) -> Result<(), String> {
    let path = default_config_path().ok_or_else(|| "ERR_CONFIG_APPDATA".to_owned())?;
    save_config_to_path(&path, config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static CFG_SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_config_path(tag: &str) -> PathBuf {
        let seq = CFG_SEQ.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir()
            .join(format!("velctx_cfg_{}_{}_{}", tag, std::process::id(), seq))
            .join("VelCtx")
            .join("config.json")
    }

    #[test]
    fn saves_and_loads_config_and_sanitizes_lists() {
        let path = temp_config_path("roundtrip");
        let cfg = AppConfig {
            language: "en".into(),
            default_format: ExportFormat::Md,
            compact_mode: CompactMode::Medium,
            respect_gitignore: false,
            line_numbers: true,
            include_binary_in_tree: true,
            secret_guard_enabled: false,
            max_file_kb: 800,
            extra_exclude_dirs: vec![" Logs ".into(), "tmp".into(), "logs".into()],
            extra_extensions: vec![".proto".into(), "GraphQL".into(), "".into()],
            active_preset: FilterPreset::RustTauri,
        };

        save_config_to_path(&path, &cfg).expect("save config should succeed");
        let loaded = load_config_from_path(&path);

        assert_eq!(loaded.language, "en");
        assert_eq!(loaded.default_format, ExportFormat::Md);
        assert_eq!(loaded.compact_mode, CompactMode::Medium);
        assert!(!loaded.respect_gitignore);
        assert!(loaded.line_numbers);
        assert!(loaded.include_binary_in_tree);
        assert!(!loaded.secret_guard_enabled);
        assert_eq!(loaded.max_file_kb, 800);
        assert_eq!(loaded.extra_exclude_dirs, vec!["logs", "tmp"]);
        assert_eq!(loaded.extra_extensions, vec!["proto", "graphql"]);
        assert_eq!(loaded.active_preset, FilterPreset::RustTauri);

        if let Some(root) = path.parent().and_then(|p| p.parent()) {
            let _ = fs::remove_dir_all(root);
        }
    }

    #[test]
    fn falls_back_to_default_when_config_json_is_corrupted_or_missing() {
        let path = temp_config_path("corrupt");
        assert_eq!(load_config_from_path(&path), AppConfig::default());

        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{ invalid json !!!").unwrap();
        assert_eq!(load_config_from_path(&path), AppConfig::default());

        if let Some(root) = path.parent().and_then(|p| p.parent()) {
            let _ = fs::remove_dir_all(root);
        }
    }

    #[test]
    fn defaults_missing_or_invalid_language_to_vi_without_losing_other_fields() {
        let path = temp_config_path("lang_compat");
        fs::create_dir_all(path.parent().unwrap()).unwrap();

        // Legacy config.json without "language" field must preserve existing fields and default language to "vi"
        fs::write(
            &path,
            r#"{"defaultFormat":"md","maxFileKb":750,"activePreset":"web"}"#,
        )
        .unwrap();
        let legacy = load_config_from_path(&path);
        assert_eq!(legacy.language, "vi");
        assert_eq!(legacy.default_format, ExportFormat::Md);
        assert_eq!(legacy.max_file_kb, 750);
        assert_eq!(legacy.active_preset, FilterPreset::Web);

        // Invalid language value recovers to "vi"
        fs::write(&path, r#"{"language":"jp","maxFileKb":600}"#).unwrap();
        let invalid = load_config_from_path(&path);
        assert_eq!(invalid.language, "vi");
        assert_eq!(invalid.max_file_kb, 600);

        if let Some(root) = path.parent().and_then(|p| p.parent()) {
            let _ = fs::remove_dir_all(root);
        }
    }
}
