use crate::compactor::{compact_content, CompactMode};
use crate::encoding::read_text_file;
use crate::scanner::{is_generated_bundle_name, normalize_path_str};
use crate::secrets::redact_secrets;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    Txt,
    Md,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportFileEntry {
    pub full_path: String,
    pub display_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportRequest {
    pub format: ExportFormat,
    pub files: Vec<ExportFileEntry>,
    pub binary_display_paths: Vec<String>,
    pub include_tree: bool,
    pub include_binary_in_tree: bool,
    pub line_numbers: bool,
    #[serde(default)]
    pub compact_mode: CompactMode,
    #[serde(default)]
    pub redact_secrets: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportStats {
    pub file_count: usize,
    pub bytes_written: u64,
    pub output_path: Option<String>,
}

struct CountingWriter<W> {
    inner: W,
    bytes: u64,
}

impl<W: Write> CountingWriter<W> {
    fn new(inner: W) -> Self {
        Self { inner, bytes: 0 }
    }
}

impl<W: Write> Write for CountingWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = self.inner.write(buf)?;
        self.bytes += n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

/// Computes a safe Markdown backtick fence longer than any consecutive backtick run in `content`.
pub fn compute_backtick_fence(content: &str) -> String {
    let mut max_run = 0usize;
    let mut current = 0usize;
    for b in content.bytes() {
        if b == b'`' {
            current += 1;
            if current > max_run {
                max_run = current;
            }
        } else {
            current = 0;
        }
    }
    let fence_len = if max_run >= 3 { max_run + 1 } else { 3 };
    "`".repeat(fence_len)
}

/// Returns an optional collision-free boundary token when file content contains `</file>`.
pub fn choose_txt_boundary(content: &str) -> Option<String> {
    if !content.to_ascii_lowercase().contains("</file>") {
        return None;
    }
    let mut idx = 1usize;
    loop {
        let token = format!("END_FILE_{idx}");
        if !content.contains(&token) {
            return Some(token);
        }
        idx += 1;
    }
}

pub fn language_for_path(display_path: &str) -> &'static str {
    let name = Path::new(display_path)
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    match name.as_str() {
        "dockerfile" => return "dockerfile",
        "makefile" => return "makefile",
        ".htaccess" => return "apache",
        "procfile" => return "yaml",
        ".gitignore" => return "gitignore",
        _ => {}
    }

    let ext = Path::new(&name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");

    match ext {
        "rs" => "rust",
        "ts" => "ts",
        "tsx" => "tsx",
        "js" => "javascript",
        "jsx" => "jsx",
        "py" => "python",
        "dart" => "dart",
        "java" => "java",
        "kt" => "kotlin",
        "cs" => "csharp",
        "cpp" => "cpp",
        "c" | "h" => "c",
        "go" => "go",
        "php" => "php",
        "html" | "aspx" | "ascx" | "master" | "cshtml" => "html",
        "css" => "css",
        "scss" => "scss",
        "json" => "json",
        "yaml" | "yml" => "yaml",
        "xml" => "xml",
        "toml" => "toml",
        "ini" => "ini",
        "sql" => "sql",
        "sh" => "bash",
        "ps1" => "powershell",
        "md" => "markdown",
        "vue" => "vue",
        "svelte" => "svelte",
        "gradle" => "groovy",
        "csv" => "csv",
        _ => "text",
    }
}

#[derive(Default)]
struct TreeNode {
    children: BTreeMap<(bool, String), TreeNode>, // (is_file, lowercase_key) -> node
    label: String,
    is_binary: bool,
}

impl TreeNode {
    fn insert(&mut self, parts: &[&str], is_binary: bool) {
        if parts.is_empty() {
            return;
        }
        let is_file = parts.len() == 1;
        let name = parts[0];
        let key = (is_file, name.to_ascii_lowercase());
        let child = self.children.entry(key).or_insert_with(|| TreeNode {
            children: BTreeMap::new(),
            label: name.to_owned(),
            is_binary: false,
        });
        if is_file {
            child.is_binary = is_binary;
        } else {
            child.insert(&parts[1..], is_binary);
        }
    }

    fn render(&self, prefix: &str, out: &mut String) {
        let len = self.children.len();
        for (i, ((is_file, _), node)) in self.children.iter().enumerate() {
            let is_last = i + 1 == len;
            let branch = if is_last { "└── " } else { "├── " };
            out.push_str(prefix);
            out.push_str(branch);
            out.push_str(&node.label);
            if !*is_file {
                out.push('/');
            } else if node.is_binary {
                out.push_str(" [binary]");
            }
            out.push('\n');

            if !node.children.is_empty() {
                let next_prefix = if is_last {
                    format!("{prefix}    ")
                } else {
                    format!("{prefix}│   ")
                };
                node.render(&next_prefix, out);
            }
        }
    }
}

pub fn build_ascii_tree(file_paths: &[&str], binary_paths: &[&str]) -> String {
    let mut root = TreeNode::default();
    for p in file_paths {
        let parts: Vec<&str> = p.split(['\\', '/']).filter(|s| !s.is_empty()).collect();
        root.insert(&parts, false);
    }
    for p in binary_paths {
        let parts: Vec<&str> = p.split(['\\', '/']).filter(|s| !s.is_empty()).collect();
        root.insert(&parts, true);
    }

    let mut out = String::new();
    let len = root.children.len();
    for (i, ((is_file, _), node)) in root.children.iter().enumerate() {
        out.push_str(&node.label);
        if !*is_file {
            out.push('/');
        } else if node.is_binary {
            out.push_str(" [binary]");
        }
        out.push('\n');
        node.render("", &mut out);
        if i + 1 < len {
            out.push('\n');
        }
    }
    out
}

fn write_content<W: Write>(writer: &mut W, content: &str, line_numbers: bool) -> io::Result<()> {
    if !line_numbers {
        writer.write_all(content.as_bytes())?;
        if !content.is_empty() && !content.ends_with('\n') {
            writer.write_all(b"\n")?;
        }
        return Ok(());
    }

    if content.is_empty() {
        return Ok(());
    }

    let total_lines = content.lines().count().max(1);
    let width = total_lines.to_string().len();
    for (idx, line) in content.lines().enumerate() {
        writeln!(writer, "{:>width$} | {}", idx + 1, line, width = width)?;
    }
    Ok(())
}

pub fn compact_header_note(mode: CompactMode) -> Option<&'static str> {
    match mode {
        CompactMode::Raw | CompactMode::Basic => None,
        CompactMode::Medium => Some(
            "[VelCtx Note | Compact: Medium] Regular comments, blank lines, and extra indentation were removed (long SQL INSERT blocks summarized). Program logic and DB schema are intact.",
        ),
        CompactMode::Ultra => Some(
            "[VelCtx Note | Compact: Ultra] Long function/method bodies (>10 lines) were folded as /* ... N dong */ or # ... N dong, and long text/data files (>120 lines) were trimmed in the middle. Imports, signatures, architecture, critical configs, and SQL DDL are intact.",
        ),
    }
}

/// Streams a bundle directly into `writer` as UTF-8 without BOM.
pub fn write_bundle<W: Write>(
    writer: W,
    request: &ExportRequest,
    exclude_output_path: Option<&str>,
) -> Result<ExportStats, String> {
    let exclude_lower = exclude_output_path
        .filter(|s| !s.trim().is_empty())
        .map(|s| normalize_path_str(s).to_ascii_lowercase());

    let active_files: Vec<&ExportFileEntry> = request
        .files
        .iter()
        .filter(|entry| {
            let norm_lower = normalize_path_str(&entry.full_path).to_ascii_lowercase();
            if exclude_lower.as_deref() == Some(norm_lower.as_str()) {
                return false;
            }
            let file_name = Path::new(&entry.full_path)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            !is_generated_bundle_name(&file_name)
        })
        .collect();

    let mut cw = CountingWriter::new(writer);
    let file_displays: Vec<&str> = active_files.iter().map(|f| f.display_path.as_str()).collect();
    let binary_displays: Vec<&str> = if request.include_binary_in_tree {
        request.binary_display_paths.iter().map(|s| s.as_str()).collect()
    } else {
        Vec::new()
    };
    let is_compact = request.compact_mode != CompactMode::Raw;

    if let Some(note) = compact_header_note(request.compact_mode) {
        writeln!(cw, "{note}").map_err(io_err)?;
    }

    match request.format {
        ExportFormat::Txt => {
            if !is_compact {
                writeln!(cw, "# DANH SACH FILE ({} file)", active_files.len()).map_err(io_err)?;
                for path in &file_displays {
                    writeln!(cw, "{path}").map_err(io_err)?;
                }
                writeln!(cw).map_err(io_err)?;

                if request.include_tree && (!file_displays.is_empty() || !binary_displays.is_empty())
                {
                    writeln!(cw, "# CAU TRUC THU MUC").map_err(io_err)?;
                    let tree = build_ascii_tree(&file_displays, &binary_displays);
                    cw.write_all(tree.as_bytes()).map_err(io_err)?;
                    writeln!(cw).map_err(io_err)?;
                }
            } else if !file_displays.is_empty() || !binary_displays.is_empty() {
                writeln!(cw, "# CAU TRUC THU MUC ({} file)", active_files.len()).map_err(io_err)?;
                let tree = build_ascii_tree(&file_displays, &binary_displays);
                cw.write_all(tree.as_bytes()).map_err(io_err)?;
            }

            let tag_suffix = if is_compact { "" } else { "\n" };

            for entry in &active_files {
                let mut raw_content = read_text_file(Path::new(&entry.full_path))?;
                if request.redact_secrets {
                    raw_content = redact_secrets(&raw_content);
                }
                let content = compact_content(&raw_content, &entry.display_path, request.compact_mode);
                match choose_txt_boundary(&content) {
                    None => {
                        writeln!(cw, "<file path=\"{}\">", entry.display_path).map_err(io_err)?;
                        write_content(&mut cw, &content, request.line_numbers).map_err(io_err)?;
                        writeln!(cw, "</file>{tag_suffix}").map_err(io_err)?;
                    }
                    Some(boundary) => {
                        writeln!(
                            cw,
                            "<file path=\"{}\" end=\"{}\">",
                            entry.display_path, boundary
                        )
                        .map_err(io_err)?;
                        write_content(&mut cw, &content, request.line_numbers).map_err(io_err)?;
                        writeln!(cw, "</file end=\"{}\">{tag_suffix}", boundary).map_err(io_err)?;
                    }
                }
            }
        }
        ExportFormat::Md => {
            if is_compact {
                writeln!(cw, "# VelCtx Bundle ({} files)", active_files.len()).map_err(io_err)?;
            } else {
                writeln!(cw, "# VelCtx Bundle ({} files)\n", active_files.len()).map_err(io_err)?;
            }

            if !file_displays.is_empty() || !binary_displays.is_empty() {
                if is_compact {
                    writeln!(cw, "## Project Tree").map_err(io_err)?;
                } else {
                    writeln!(cw, "## Project Tree\n").map_err(io_err)?;
                }
                writeln!(cw, "```text").map_err(io_err)?;
                let tree = build_ascii_tree(&file_displays, &binary_displays);
                cw.write_all(tree.as_bytes()).map_err(io_err)?;
                if is_compact {
                    writeln!(cw, "```").map_err(io_err)?;
                } else {
                    writeln!(cw, "```\n").map_err(io_err)?;
                }
            }

            for entry in &active_files {
                let mut raw_content = read_text_file(Path::new(&entry.full_path))?;
                if request.redact_secrets {
                    raw_content = redact_secrets(&raw_content);
                }
                let content = compact_content(&raw_content, &entry.display_path, request.compact_mode);
                let fence = compute_backtick_fence(&content);
                let lang = language_for_path(&entry.display_path);

                if is_compact {
                    writeln!(cw, "## {}", entry.display_path).map_err(io_err)?;
                } else {
                    writeln!(cw, "## {}\n", entry.display_path).map_err(io_err)?;
                }
                writeln!(cw, "{fence}{lang}").map_err(io_err)?;
                write_content(&mut cw, &content, request.line_numbers).map_err(io_err)?;
                if is_compact {
                    writeln!(cw, "{fence}").map_err(io_err)?;
                } else {
                    writeln!(cw, "{fence}\n").map_err(io_err)?;
                }
            }
        }
    }

    cw.flush().map_err(io_err)?;
    Ok(ExportStats {
        file_count: active_files.len(),
        bytes_written: cw.bytes,
        output_path: exclude_output_path.map(|s| s.to_owned()),
    })
}

pub fn export_bundle_to_file(
    request: &ExportRequest,
    output_path: &str,
) -> Result<ExportStats, String> {
    let file =
        File::create(output_path).map_err(|e| format!("ERR_FILE_CREATE: {output_path} | {e}"))?;
    let writer = BufWriter::new(file);
    write_bundle(writer, request, Some(output_path))
}

pub fn render_bundle_to_string(request: &ExportRequest) -> Result<(String, ExportStats), String> {
    let mut buf = Vec::new();
    let stats = write_bundle(&mut buf, request, None)?;
    let text = String::from_utf8(buf).map_err(|e| format!("ERR_UTF8: {e}"))?;
    Ok((text, stats))
}

#[repr(C)]
struct SystemTimeWin {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetLocalTime(lp_system_time: *mut SystemTimeWin);
}

pub fn local_timestamp_compact() -> String {
    let mut st = SystemTimeWin {
        year: 0,
        month: 0,
        day_of_week: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        milliseconds: 0,
    };
    unsafe {
        GetLocalTime(&mut st);
    }
    format!(
        "{:04}{:02}{:02}_{:02}{:02}{:02}",
        st.year, st.month, st.day, st.hour, st.minute, st.second
    )
}

pub fn suggest_default_output_path(roots: &[String], format: ExportFormat) -> String {
    let ext = match format {
        ExportFormat::Txt => "txt",
        ExportFormat::Md => "md",
    };
    let filename = format!("velctx_{}.{ext}", local_timestamp_compact());

    if let Some(first) = roots.first() {
        let norm = normalize_path_str(first);
        let p = Path::new(&norm);
        let dir = p
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or(p);
        return dir.join(filename).to_string_lossy().into_owned();
    }
    filename
}

fn io_err(e: io::Error) -> String {
    format!("ERR_IO_WRITE: {e}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static EXP_SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let seq = EXP_SEQ.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!(
            "velctx_exp_{}_{}_{}",
            tag,
            std::process::id(),
            seq
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn computes_dynamic_backtick_fence_for_nested_markdown_fences() {
        assert_eq!(compute_backtick_fence("plain text"), "```");
        assert_eq!(compute_backtick_fence("inline `code` and ``two``"), "```");
        assert_eq!(compute_backtick_fence("```rust\nfn a(){}\n```"), "````");
        assert_eq!(
            compute_backtick_fence("````md\n```js\n1\n```\n````"),
            "`````"
        );
    }

    #[test]
    fn exports_markdown_with_dynamic_fence_tree_and_line_numbers() {
        let dir = temp_dir("md_export");
        let md_file = dir.join("README.md");
        fs::write(&md_file, "# Doc\n````md\n```rust\nfn x(){}\n```\n````\n").unwrap();

        let req = ExportRequest {
            format: ExportFormat::Md,
            files: vec![ExportFileEntry {
                full_path: md_file.to_string_lossy().into_owned(),
                display_path: r"proj\README.md".into(),
            }],
            binary_display_paths: vec![r"proj\assets\logo.png".into()],
            include_tree: true,
            include_binary_in_tree: true,
            line_numbers: true,
            compact_mode: CompactMode::Raw,
            redact_secrets: false,
        };

        let (text, stats) = render_bundle_to_string(&req).unwrap();
        assert_eq!(stats.file_count, 1);
        assert!(text.contains("## proj\\README.md"));
        assert!(text.contains("`````markdown\n"));
        assert!(text.contains("1 | # Doc\n"));
        assert!(text.contains("logo.png [binary]"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn exports_txt_safely_when_content_contains_closing_file_tag_and_excludes_self_output() {
        let dir = temp_dir("txt_export");
        let code_file = dir.join("sample.xml");
        let out_file = dir.join("custom_out.txt");
        fs::write(&code_file, "<root></file></root>").unwrap();
        fs::write(&out_file, "should not be included").unwrap();

        let req = ExportRequest {
            format: ExportFormat::Txt,
            files: vec![
                ExportFileEntry {
                    full_path: code_file.to_string_lossy().into_owned(),
                    display_path: r"demo\sample.xml".into(),
                },
                ExportFileEntry {
                    full_path: out_file.to_string_lossy().into_owned(),
                    display_path: r"demo\custom_out.txt".into(),
                },
            ],
            binary_display_paths: vec![],
            include_tree: true,
            include_binary_in_tree: false,
            line_numbers: false,
            compact_mode: CompactMode::Raw,
            redact_secrets: false,
        };

        let stats = export_bundle_to_file(&req, &out_file.to_string_lossy()).unwrap();
        assert_eq!(stats.file_count, 1);

        let written = fs::read_to_string(&out_file).unwrap();
        assert!(written.starts_with("# DANH SACH FILE (1 file)\n"));
        assert!(written.contains("<file path=\"demo\\sample.xml\" end=\"END_FILE_1\">"));
        assert!(written.contains("</file end=\"END_FILE_1\">"));
        assert!(!written.contains("should not be included"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn compact_header_note_present_only_in_medium_and_ultra_and_sizes_decrease() {
        let dir = temp_dir("compact_export");
        let b64 = "C".repeat(250);
        let mut src = format!(
            "\n\n// Top file explanation\n/* Block explanation */\nimport svc from './svc';   \n\n\nconst img = \"data:image/png;base64,{b64}\";\nexport class Worker {{\n    // run heavy work\n    execute() {{\n"
        );
        for i in 1..=15 {
            src.push_str(&format!("        const item{i} = {i} + 1; // inline note {i}\n"));
        }
        src.push_str("        return item15;\n    }\n}\n");

        let f1 = dir.join("worker.ts");
        let f2 = dir.join("helper.ts");
        fs::write(&f1, &src).unwrap();
        fs::write(&f2, "// helper note\nexport const ok = true;\n").unwrap();

        let make_req = |mode| ExportRequest {
            format: ExportFormat::Txt,
            files: vec![
                ExportFileEntry {
                    full_path: f1.to_string_lossy().into_owned(),
                    display_path: r"app\worker.ts".into(),
                },
                ExportFileEntry {
                    full_path: f2.to_string_lossy().into_owned(),
                    display_path: r"app\helper.ts".into(),
                },
            ],
            binary_display_paths: vec![],
            include_tree: true,
            include_binary_in_tree: false,
            line_numbers: false,
            compact_mode: mode,
            redact_secrets: false,
        };

        let (raw_txt, _) = render_bundle_to_string(&make_req(CompactMode::Raw)).unwrap();
        let (basic_txt, _) = render_bundle_to_string(&make_req(CompactMode::Basic)).unwrap();
        let (med_txt, _) = render_bundle_to_string(&make_req(CompactMode::Medium)).unwrap();
        let (ultra_txt, _) = render_bundle_to_string(&make_req(CompactMode::Ultra)).unwrap();

        assert!(!raw_txt.contains("[VelCtx Note"));
        assert!(!basic_txt.contains("[VelCtx Note"));
        assert!(med_txt.starts_with("[VelCtx Note | Compact: Medium]"));
        assert!(ultra_txt.starts_with("[VelCtx Note | Compact: Ultra]"));

        // Non-raw TXT should not repeat DANH SACH FILE list and should drop blank lines between tags
        assert!(raw_txt.contains("# DANH SACH FILE"));
        assert!(!basic_txt.contains("# DANH SACH FILE"));
        assert!(basic_txt.contains("</file>\n<file path="));

        assert!(
            ultra_txt.len() < med_txt.len()
                && med_txt.len() < basic_txt.len()
                && basic_txt.len() <= raw_txt.len(),
            "expected ultra ({}) < med ({}) < basic ({}) <= raw ({})",
            ultra_txt.len(),
            med_txt.len(),
            basic_txt.len(),
            raw_txt.len()
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
