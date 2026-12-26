use crate::config::FilterPreset;
use crate::encoding::{decode_text_bytes, is_binary_sample, probe_file_sample};
use ignore::WalkBuilder;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

const IGNORED_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    "dist",
    "build",
    ".next",
    ".dart_tool",
    "__pycache__",
    ".venv",
    "vendor",
    "bin",
    "obj",
    ".vs",
    "packages",
    ".idea",
];

const IGNORED_LOCK_FILES: &[&str] = &[
    "package-lock.json",
    "yarn.lock",
    "pnpm-lock.yaml",
    "pubspec.lock",
    "cargo.lock",
    "composer.lock",
];

const ALLOWED_EXTENSIONS: &[&str] = &[
    "txt", "md", "json", "yaml", "yml", "xml", "html", "css", "scss", "js", "jsx", "ts", "tsx",
    "py", "dart", "java", "kt", "cs", "cpp", "c", "h", "sql", "sh", "ps1", "csv", "ini", "toml",
    "gitignore", "example", "php", "rs", "aspx", "ascx", "master", "cshtml", "vue", "svelte",
    "go", "gradle",
];

const SPECIAL_ALLOWED_NAMES: &[&str] = &[
    "dockerfile",
    "makefile",
    ".htaccess",
    "procfile",
    ".gitignore",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RootInfo {
    pub path: String,
    pub label: String,
    pub use_full_path: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScannedFile {
    pub full_path: String,
    pub display_path: String,
    pub root_index: usize,
    pub size_bytes: u64,
    pub char_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SkipKind {
    Sensitive,
    TooLarge,
    Binary,
    Unreadable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkippedFile {
    pub full_path: String,
    pub display_path: String,
    pub size_bytes: u64,
    pub reason: String,
    pub kind: SkipKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit_kb: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanOptions {
    pub respect_gitignore: bool,
    pub max_file_size_kb: u64,
    pub exclude_output_path: Option<String>,
    #[serde(default)]
    pub active_preset: FilterPreset,
    #[serde(default)]
    pub extra_exclude_dirs: Vec<String>,
    #[serde(default)]
    pub extra_extensions: Vec<String>,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            respect_gitignore: true,
            max_file_size_kb: 500,
            exclude_output_path: None,
            active_preset: FilterPreset::All,
            extra_exclude_dirs: Vec::new(),
            extra_extensions: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub roots: Vec<RootInfo>,
    pub files: Vec<ScannedFile>,
    pub skipped: Vec<SkippedFile>,
}

/// Normalizes a Windows path: resolves canonical path when possible, strips verbatim `\\?\`,
/// standardizes separators to `\`, and keeps trailing `\` only for drive roots (`D:\`).
pub fn normalize_path_str(raw: &str) -> String {
    let trimmed = raw.trim().trim_matches('"');
    let candidate = Path::new(trimmed);
    let resolved = if let Ok(canon) = fs::canonicalize(candidate) {
        canon
    } else if let (Some(parent), Some(name)) = (candidate.parent(), candidate.file_name()) {
        if let Ok(canon_parent) = fs::canonicalize(parent) {
            canon_parent.join(name)
        } else {
            PathBuf::from(trimmed)
        }
    } else {
        PathBuf::from(trimmed)
    };

    clean_windows_path(&resolved.to_string_lossy())
}

pub fn clean_windows_path(s: &str) -> String {
    let mut out = s.replace('/', "\\");
    if let Some(rest) = out.strip_prefix(r"\\?\UNC\") {
        out = format!(r"\\{rest}");
    } else if let Some(rest) = out.strip_prefix(r"\\?\") {
        out = rest.to_owned();
    }

    // Bare drive like "D:" -> "D:\"
    if out.len() == 2 && out.as_bytes()[0].is_ascii_alphabetic() && out.as_bytes()[1] == b':' {
        out.push('\\');
        return out;
    }

    // Trim trailing backslashes except for drive roots like "D:\"
    while out.ends_with('\\') && !(out.len() == 3 && out.as_bytes()[1] == b':') {
        out.pop();
    }
    out
}

pub fn is_drive_root(norm_path: &str) -> bool {
    let b = norm_path.as_bytes();
    b.len() == 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\'
}

pub fn root_label_for_path(norm_path: &str) -> String {
    if is_drive_root(norm_path) {
        let drive = (norm_path.as_bytes()[0] as char).to_ascii_uppercase();
        return format!("{drive}_Drive");
    }
    Path::new(norm_path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| norm_path.to_owned())
}

pub fn prepare_roots(raw_roots: &[String]) -> Vec<RootInfo> {
    let mut seen = HashSet::new();
    let mut deduped = Vec::new();

    for raw in raw_roots {
        if raw.trim().is_empty() {
            continue;
        }
        let norm = normalize_path_str(raw);
        let key = norm.to_ascii_lowercase();
        if seen.insert(key) {
            let label = root_label_for_path(&norm);
            deduped.push(RootInfo {
                path: norm,
                label,
                use_full_path: false,
            });
        }
    }

    let mut label_counts: HashMap<String, usize> = HashMap::new();
    for root in &deduped {
        *label_counts.entry(root.label.to_ascii_lowercase()).or_insert(0) += 1;
    }
    for root in &mut deduped {
        if label_counts.get(&root.label.to_ascii_lowercase()).copied().unwrap_or(0) > 1 {
            root.use_full_path = true;
        }
    }

    deduped
}

pub fn format_display_path(root: &RootInfo, full_norm_path: &str) -> String {
    if root.use_full_path {
        return full_norm_path.to_owned();
    }
    let root_path = Path::new(&root.path);
    let file_path = Path::new(full_norm_path);
    if let Ok(rel) = file_path.strip_prefix(root_path) {
        let rel_str = rel.to_string_lossy().replace('/', "\\");
        if rel_str.is_empty() {
            root.label.clone()
        } else {
            format!(r"{}\{}", root.label, rel_str)
        }
    } else {
        full_norm_path.to_owned()
    }
}

pub fn is_ignored_dir_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    IGNORED_DIRS.iter().any(|d| *d == lower)
}

pub fn is_lock_or_minified_file(file_name: &str) -> bool {
    let lower = file_name.to_ascii_lowercase();
    if IGNORED_LOCK_FILES.iter().any(|f| *f == lower) {
        return true;
    }
    lower.ends_with(".min.js") || lower.ends_with(".min.css")
}

pub fn is_generated_bundle_name(file_name: &str) -> bool {
    let lower = file_name.to_ascii_lowercase();
    let matches_prefix = lower.starts_with("bundle_all_") || lower.starts_with("velctx_");
    let matches_ext = lower.ends_with(".txt") || lower.ends_with(".md");
    matches_prefix && matches_ext
}

pub fn is_sensitive_file(file_name: &str) -> bool {
    let lower = file_name.to_ascii_lowercase();
    if lower == ".env" || (lower.starts_with(".env.") && lower != ".env.example") {
        return true;
    }
    if lower.ends_with(".key") || lower.ends_with(".pem") {
        return true;
    }
    if lower == "config.json" || lower == "usage.json" || lower == "web.config" {
        return true;
    }
    if lower.starts_with("appsettings") && lower.ends_with(".json") {
        return true;
    }
    false
}

pub fn is_allowed_source_file(file_name: &str) -> bool {
    is_allowed_for_preset(file_name, FilterPreset::All, &[])
}

pub fn is_allowed_for_preset(
    file_name: &str,
    preset: FilterPreset,
    extra_extensions: &[String],
) -> bool {
    let lower = file_name.to_ascii_lowercase();
    if preset.special_names().iter().any(|n| *n == lower) {
        return true;
    }
    if let Some(ext) = Path::new(&lower).extension().and_then(|e| e.to_str()) {
        if extra_extensions.iter().any(|e| e == ext) {
            return true;
        }
        return match preset.extensions() {
            Some(list) => list.iter().any(|a| *a == ext),
            None => ALLOWED_EXTENSIONS.iter().any(|a| *a == ext)
                || SPECIAL_ALLOWED_NAMES.iter().any(|n| *n == lower),
        };
    }
    false
}

pub fn scan_directories(raw_roots: &[String], options: &ScanOptions) -> ScanResult {
    let roots = prepare_roots(raw_roots);
    let max_bytes = options.max_file_size_kb.saturating_mul(1024);
    let exclude_norm_lower = options
        .exclude_output_path
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| normalize_path_str(s).to_ascii_lowercase());

    let extra_dirs: HashSet<String> = options
        .extra_exclude_dirs
        .iter()
        .map(|d| d.trim().to_ascii_lowercase())
        .filter(|d| !d.is_empty())
        .collect();
    let extra_exts: Vec<String> = options
        .extra_extensions
        .iter()
        .map(|e| e.trim().trim_start_matches('.').to_ascii_lowercase())
        .filter(|e| !e.is_empty())
        .collect();

    let mut seen_files: HashSet<String> = HashSet::new();
    let mut files: Vec<ScannedFile> = Vec::new();
    let mut skipped: Vec<SkippedFile> = Vec::new();

    for (root_index, root) in roots.iter().enumerate() {
        let root_path = Path::new(&root.path);
        if !root_path.is_dir() {
            continue;
        }

        let extra_dirs_filter = extra_dirs.clone();
        let mut builder = WalkBuilder::new(root_path);
        builder
            .follow_links(false)
            .hidden(false)
            .ignore(false)
            .git_ignore(options.respect_gitignore)
            .git_global(options.respect_gitignore)
            .git_exclude(options.respect_gitignore)
            .parents(options.respect_gitignore)
            .require_git(false)
            .filter_entry(move |entry| {
                if entry.depth() == 0 {
                    return true;
                }
                if entry.file_type().is_some_and(|ft| ft.is_dir()) {
                    let name = entry.file_name().to_string_lossy();
                    let lower = name.to_ascii_lowercase();
                    return !is_ignored_dir_name(&lower) && !extra_dirs_filter.contains(&lower);
                }
                true
            });

        for entry_res in builder.build() {
            let entry = match entry_res {
                Ok(e) => e,
                Err(err) => {
                    // Surface unreadable path without halting scan
                    if let Some(err_path) = extract_error_path(&err) {
                        let full = normalize_path_str(&err_path.to_string_lossy());
                        if seen_files.insert(full.to_ascii_lowercase()) {
                            skipped.push(SkippedFile {
                                display_path: format_display_path(root, &full),
                                full_path: full,
                                size_bytes: 0,
                                reason: "Không đọc được (lỗi quyền truy cập)".into(),
                                kind: SkipKind::Unreadable,
                                limit_kb: None,
                            });
                        }
                    }
                    continue;
                }
            };

            if !entry.file_type().is_some_and(|ft| ft.is_file()) {
                continue;
            }

            let file_name = entry.file_name().to_string_lossy().into_owned();
            if is_lock_or_minified_file(&file_name) || is_generated_bundle_name(&file_name) {
                continue;
            }

            let full_path = normalize_path_str(&entry.path().to_string_lossy());
            let full_lower = full_path.to_ascii_lowercase();

            if exclude_norm_lower.as_deref() == Some(full_lower.as_str()) {
                continue;
            }
            if !seen_files.insert(full_lower) {
                continue;
            }

            let display_path = format_display_path(root, &full_path);
            let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);

            if is_sensitive_file(&file_name) {
                skipped.push(SkippedFile {
                    full_path,
                    display_path,
                    size_bytes,
                    reason: "Nhạy cảm".into(),
                    kind: SkipKind::Sensitive,
                    limit_kb: None,
                });
                continue;
            }

            let allowed = is_allowed_for_preset(&file_name, options.active_preset, &extra_exts);
            if !allowed {
                // Probe first 8 KB so binary assets (images, exe, pdf) appear in Skipped & optional tree
                if let Ok(sample) = probe_file_sample(entry.path()) {
                    if is_binary_sample(&sample) {
                        skipped.push(SkippedFile {
                            full_path,
                            display_path,
                            size_bytes,
                            reason: "Nhị phân".into(),
                            kind: SkipKind::Binary,
                            limit_kb: None,
                        });
                    }
                }
                continue;
            }

            if max_bytes > 0 && size_bytes > max_bytes {
                let actual_kb = (size_bytes + 1023) / 1024;
                skipped.push(SkippedFile {
                    full_path,
                    display_path,
                    size_bytes,
                    reason: format!("Vượt giới hạn ({actual_kb} KB > {} KB)", options.max_file_size_kb),
                    kind: SkipKind::TooLarge,
                    limit_kb: Some(options.max_file_size_kb),
                });
                continue;
            }

            let sample = match probe_file_sample(entry.path()) {
                Ok(s) => s,
                Err(_) => {
                    skipped.push(SkippedFile {
                        full_path,
                        display_path,
                        size_bytes,
                        reason: "Không đọc được (lỗi quyền truy cập)".into(),
                        kind: SkipKind::Unreadable,
                        limit_kb: None,
                    });
                    continue;
                }
            };

            if is_binary_sample(&sample) {
                skipped.push(SkippedFile {
                    full_path,
                    display_path,
                    size_bytes,
                    reason: "Nhị phân".into(),
                    kind: SkipKind::Binary,
                    limit_kb: None,
                });
                continue;
            }

            let char_count = if size_bytes <= sample.len() as u64 {
                decode_text_bytes(&sample).chars().count()
            } else {
                match fs::read(entry.path()) {
                    Ok(bytes) => decode_text_bytes(&bytes).chars().count(),
                    Err(_) => {
                        skipped.push(SkippedFile {
                            full_path,
                            display_path,
                            size_bytes,
                            reason: "Không đọc được (lỗi quyền truy cập)".into(),
                            kind: SkipKind::Unreadable,
                            limit_kb: None,
                        });
                        continue;
                    }
                }
            };

            files.push(ScannedFile {
                full_path,
                display_path,
                root_index,
                size_bytes,
                char_count,
            });
        }
    }

    files.sort_by(|a, b| a.display_path.to_ascii_lowercase().cmp(&b.display_path.to_ascii_lowercase()));
    skipped.sort_by(|a, b| a.display_path.to_ascii_lowercase().cmp(&b.display_path.to_ascii_lowercase()));

    ScanResult {
        roots,
        files,
        skipped,
    }
}

fn extract_error_path(err: &ignore::Error) -> Option<&Path> {
    match err {
        ignore::Error::WithPath { path, .. } => Some(path.as_path()),
        ignore::Error::WithDepth { err, .. } => extract_error_path(err),
        ignore::Error::WithLineNumber { err, .. } => extract_error_path(err),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(tag: &str) -> Self {
            let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "velctx_test_{}_{}_{}",
                tag,
                std::process::id(),
                seq
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("create temp test dir");
            Self { path }
        }

        fn write(&self, rel: &str, content: &[u8]) -> PathBuf {
            let p = self.path.join(rel);
            if let Some(parent) = p.parent() {
                fs::create_dir_all(parent).expect("create parent dirs");
            }
            fs::write(&p, content).expect("write test file");
            p
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn handles_leaf_collision_and_drive_root_naming() {
        assert_eq!(root_label_for_path(r"D:\"), "D_Drive");
        assert_eq!(root_label_for_path(&clean_windows_path("d:/")), "D_Drive");

        let tmp = TempDir::new("leaf_collision");
        let dir_a = tmp.path.join("alpha").join("App");
        let dir_b = tmp.path.join("beta").join("app");
        let dir_c = tmp.path.join("gamma").join("unique");
        tmp.write(r"alpha\App\main.rs", b"fn main() {}");
        tmp.write(r"beta\app\lib.rs", b"pub fn x() {}");
        tmp.write(r"gamma\unique\util.rs", b"pub fn u() {}");

        let res = scan_directories(
            &[
                dir_a.to_string_lossy().into_owned(),
                dir_b.to_string_lossy().into_owned(),
                dir_c.to_string_lossy().into_owned(),
            ],
            &ScanOptions::default(),
        );

        assert_eq!(res.roots.len(), 3);
        assert!(res.roots[0].use_full_path);
        assert!(res.roots[1].use_full_path);
        assert!(!res.roots[2].use_full_path);

        let displays: Vec<&str> = res.files.iter().map(|f| f.display_path.as_str()).collect();
        let norm_a = normalize_path_str(&dir_a.join("main.rs").to_string_lossy());
        let norm_b = normalize_path_str(&dir_b.join("lib.rs").to_string_lossy());
        assert!(displays.contains(&norm_a.as_str()));
        assert!(displays.contains(&norm_b.as_str()));
        assert!(displays.contains(&r"unique\util.rs"));
    }

    #[test]
    fn deduplicates_files_when_both_parent_and_child_folders_selected() {
        let tmp = TempDir::new("dedup_parent_child");
        tmp.write(r"root.rs", b"fn root() {}");
        tmp.write(r"sub\child.rs", b"fn child() {}");

        let parent = tmp.path.to_string_lossy().into_owned();
        let child = tmp.path.join("sub").to_string_lossy().into_owned();

        let res = scan_directories(&[parent, child], &ScanOptions::default());
        assert_eq!(res.files.len(), 2);
        let child_hits = res
            .files
            .iter()
            .filter(|f| f.full_path.to_ascii_lowercase().ends_with("child.rs"))
            .count();
        assert_eq!(child_hits, 1);
    }

    #[test]
    fn excludes_target_output_file_and_old_bundle_files() {
        let tmp = TempDir::new("exclude_outputs");
        tmp.write("app.rs", b"fn app() {}");
        let custom_out = tmp.write("my_export.txt", b"old output");
        tmp.write("bundle_all_20260101.txt", b"old");
        tmp.write("BUNDLE_ALL_old.MD", b"old");
        tmp.write("velctx_20261227_010101.txt", b"old");
        tmp.write("velctx_20261227_010101.md", b"old");

        let opts = ScanOptions {
            respect_gitignore: true,
            max_file_size_kb: 500,
            exclude_output_path: Some(custom_out.to_string_lossy().into_owned()),
            ..ScanOptions::default()
        };
        let res = scan_directories(&[tmp.path.to_string_lossy().into_owned()], &opts);

        assert_eq!(res.files.len(), 1);
        assert!(res.files[0].display_path.ends_with("app.rs"));
    }

    #[test]
    fn respects_gitignore_allows_extensionless_and_blocks_sensitive_files() {
        let tmp = TempDir::new("gitignore_sensitive");
        tmp.write(".gitignore", b"ignored_dir/\nsecret_note.txt\n");
        tmp.write("ignored_dir\\a.rs", b"fn ignored() {}");
        tmp.write("secret_note.txt", b"ignored by gitignore");
        tmp.write("Dockerfile", b"FROM rust:1.80");
        tmp.write("Makefile", b"all:\n\techo ok");
        tmp.write(".htaccess", b"RewriteEngine On");
        tmp.write("Procfile", b"web: ./velctx");
        tmp.write(".env", b"API_KEY=123");
        tmp.write(".env.local", b"TOKEN=abc");
        tmp.write(".env.example", b"API_KEY=changeme");
        tmp.write("config.json", b"{\"secret\":true}");
        tmp.write("usage.json", b"{}");
        tmp.write("Web.config", b"<configuration/>");
        tmp.write("appsettings.Production.json", b"{}");
        tmp.write("private.key", b"key");
        tmp.write("cert.pem", b"pem");
        tmp.write("node_modules\\pkg\\index.js", b"module.exports = 1;");
        tmp.write("package-lock.json", b"{}");
        tmp.write("bundle.min.js", b"console.log(1)");

        let res = scan_directories(
            &[tmp.path.to_string_lossy().into_owned()],
            &ScanOptions::default(),
        );

        let included: Vec<&str> = res
            .files
            .iter()
            .map(|f| Path::new(&f.full_path).file_name().unwrap().to_str().unwrap())
            .collect();
        assert!(included.contains(&"Dockerfile"));
        assert!(included.contains(&"Makefile"));
        assert!(included.contains(&".htaccess"));
        assert!(included.contains(&"Procfile"));
        assert!(included.contains(&".gitignore"));
        assert!(included.contains(&".env.example"));
        assert!(!included.contains(&"a.rs"));
        assert!(!included.contains(&"secret_note.txt"));
        assert!(!included.contains(&".env"));
        assert!(!included.contains(&"config.json"));
        assert!(!included.contains(&"index.js"));
        assert!(!included.contains(&"package-lock.json"));
        assert!(!included.contains(&"bundle.min.js"));

        let sensitive_names: Vec<&str> = res
            .skipped
            .iter()
            .filter(|s| s.kind == SkipKind::Sensitive && s.reason == "Nhạy cảm")
            .map(|s| Path::new(&s.full_path).file_name().unwrap().to_str().unwrap())
            .collect();
        for expected in [
            ".env",
            ".env.local",
            "config.json",
            "usage.json",
            "Web.config",
            "appsettings.Production.json",
            "private.key",
            "cert.pem",
        ] {
            assert!(
                sensitive_names.contains(&expected),
                "expected sensitive file skipped: {expected}"
            );
        }

        // Turning respect_gitignore off should include gitignored files
        let res_no_gi = scan_directories(
            &[tmp.path.to_string_lossy().into_owned()],
            &ScanOptions {
                respect_gitignore: false,
                ..ScanOptions::default()
            },
        );
        let included_no_gi: Vec<&str> = res_no_gi
            .files
            .iter()
            .map(|f| Path::new(&f.full_path).file_name().unwrap().to_str().unwrap())
            .collect();
        assert!(included_no_gi.contains(&"a.rs"));
        assert!(included_no_gi.contains(&"secret_note.txt"));
    }

    #[test]
    fn skips_binary_and_oversized_files_and_decodes_utf16_le_vietnamese() {
        let tmp = TempDir::new("binary_utf16_size");
        tmp.write("fake_text.txt", b"hello\x00world");
        tmp.write("image.png", b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR");
        tmp.write("huge.txt", &vec![b'a'; 3 * 1024]);

        let vn = "Xin chào từ UTF-16 LE: Đỗ Văn Ư!";
        let mut utf16 = vec![0xFFu8, 0xFEu8];
        for u in vn.encode_utf16() {
            utf16.extend_from_slice(&u.to_le_bytes());
        }
        let vn_path = tmp.write("vietnamese.txt", &utf16);

        let res = scan_directories(
            &[tmp.path.to_string_lossy().into_owned()],
            &ScanOptions {
                respect_gitignore: true,
                max_file_size_kb: 2,
                exclude_output_path: None,
                ..ScanOptions::default()
            },
        );

        assert_eq!(res.files.len(), 1);
        assert_eq!(
            Path::new(&res.files[0].full_path).file_name().unwrap(),
            "vietnamese.txt"
        );
        assert_eq!(
            crate::encoding::read_text_file(&vn_path).unwrap(),
            vn
        );

        assert!(res
            .skipped
            .iter()
            .any(|s| s.kind == SkipKind::Binary && s.display_path.ends_with("fake_text.txt")));
        assert!(res
            .skipped
            .iter()
            .any(|s| s.kind == SkipKind::Binary && s.display_path.ends_with("image.png")));
        assert!(res
            .skipped
            .iter()
            .any(|s| s.kind == SkipKind::TooLarge && s.display_path.ends_with("huge.txt")));
    }

    #[test]
    fn applies_filter_presets_and_extra_exclude_dirs_and_extensions() {
        let tmp = TempDir::new("presets_extras");
        tmp.write("lib\\main.dart", b"void main() {}");
        tmp.write("pubspec.yaml", b"name: demo");
        tmp.write("src\\main.rs", b"fn main() {}");
        tmp.write("Cargo.toml", b"[package]\nname = \"demo\"");
        tmp.write("web\\index.html", b"<h1>Hi</h1>");
        tmp.write("proto\\api.proto", b"syntax = \"proto3\";");
        tmp.write("generated_junk\\skip.dart", b"void skip() {}");

        let root_str = tmp.path.to_string_lossy().into_owned();

        let flutter_res = scan_directories(
            &[root_str.clone()],
            &ScanOptions {
                active_preset: FilterPreset::FlutterDart,
                extra_exclude_dirs: vec!["generated_junk".into()],
                extra_extensions: vec![".proto".into()],
                ..ScanOptions::default()
            },
        );
        let flutter_names: Vec<&str> = flutter_res
            .files
            .iter()
            .map(|f| Path::new(&f.full_path).file_name().unwrap().to_str().unwrap())
            .collect();
        assert!(flutter_names.contains(&"main.dart"));
        assert!(flutter_names.contains(&"pubspec.yaml"));
        assert!(flutter_names.contains(&"api.proto"));
        assert!(!flutter_names.contains(&"main.rs"));
        assert!(!flutter_names.contains(&"index.html"));
        assert!(!flutter_names.contains(&"skip.dart"));

        let rust_res = scan_directories(
            &[root_str],
            &ScanOptions {
                active_preset: FilterPreset::RustTauri,
                ..ScanOptions::default()
            },
        );
        let rust_names: Vec<&str> = rust_res
            .files
            .iter()
            .map(|f| Path::new(&f.full_path).file_name().unwrap().to_str().unwrap())
            .collect();
        assert!(rust_names.contains(&"main.rs"));
        assert!(rust_names.contains(&"Cargo.toml"));
        assert!(rust_names.contains(&"index.html"));
        assert!(!rust_names.contains(&"main.dart"));
        assert!(!rust_names.contains(&"pubspec.yaml"));
    }
}
