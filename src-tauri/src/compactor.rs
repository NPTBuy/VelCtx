use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CompactMode {
    #[default]
    Raw,
    Basic,
    Medium,
    Ultra,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LangFamily {
    CStyle { is_css: bool, is_rust: bool },
    HashComment { keep_indent: bool, is_python: bool },
    Markup,
    Sql,
    Json,
    Prose,
    Other,
}

pub fn compact_content(content: &str, display_path: &str, mode: CompactMode) -> String {
    match mode {
        CompactMode::Raw => content.to_owned(),
        CompactMode::Basic => compact_basic(content),
        CompactMode::Medium => compact_medium(content, display_path),
        CompactMode::Ultra => compact_ultra(content, display_path),
    }
}

pub fn is_critical_config_file(display_path: &str) -> bool {
    let name = file_name_lower(display_path);
    matches!(
        name.as_str(),
        "package.json"
            | "cargo.toml"
            | "composer.json"
            | "pubspec.yaml"
            | "tauri.conf.json"
    ) || name.ends_with(".csproj")
}

fn file_name_lower(display_path: &str) -> String {
    Path::new(display_path)
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}

fn classify_language(display_path: &str) -> LangFamily {
    let name = file_name_lower(display_path);
    match name.as_str() {
        "makefile" => {
            return LangFamily::HashComment {
                keep_indent: true,
                is_python: false,
            };
        }
        "dockerfile" | ".htaccess" | "procfile" | ".gitignore" => {
            return LangFamily::HashComment {
                keep_indent: false,
                is_python: false,
            };
        }
        _ => {}
    }

    let ext = Path::new(&name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");

    match ext {
        "css" | "scss" => LangFamily::CStyle {
            is_css: true,
            is_rust: false,
        },
        "rs" => LangFamily::CStyle {
            is_css: false,
            is_rust: true,
        },
        "js" | "jsx" | "ts" | "tsx" | "php" | "dart" | "cs" | "java" | "kt" | "cpp" | "c"
        | "h" | "go" | "gradle" => LangFamily::CStyle {
            is_css: false,
            is_rust: false,
        },
        "py" => LangFamily::HashComment {
            keep_indent: true,
            is_python: true,
        },
        "yml" | "yaml" => LangFamily::HashComment {
            keep_indent: true,
            is_python: false,
        },
        "sh" | "ps1" | "toml" | "ini" => LangFamily::HashComment {
            keep_indent: false,
            is_python: false,
        },
        "html" | "xml" | "aspx" | "ascx" | "master" | "cshtml" | "vue" | "svelte" => {
            LangFamily::Markup
        }
        "sql" => LangFamily::Sql,
        "json" => LangFamily::Json,
        "md" | "txt" => LangFamily::Prose,
        _ => LangFamily::Other,
    }
}

fn normalize_newlines(input: &str) -> String {
    if input.contains('\r') {
        input.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        input.to_owned()
    }
}

fn compact_basic(content: &str) -> String {
    let normalized = normalize_newlines(content);
    let no_b64 = shorten_embedded_base64(&normalized);
    let no_svg = shorten_long_svg_paths(&no_b64);
    cleanup_whitespace_basic(&no_svg)
}

fn cleanup_whitespace_basic(text: &str) -> String {
    let mut lines: Vec<&str> = Vec::new();
    let mut prev_blank = false;

    for raw_line in text.split('\n') {
        let trimmed = raw_line.trim_end_matches([' ', '\t']);
        if trimmed.is_empty() {
            if !lines.is_empty() && !prev_blank {
                lines.push("");
                prev_blank = true;
            }
        } else {
            lines.push(trimmed);
            prev_blank = false;
        }
    }

    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }

    lines.join("\n")
}

/// Replaces `data:[a-zA-Z0-9/+.-]+;base64,[A-Za-z0-9+/=]{200,}` with `data:...;base64,[omitted]`.
fn shorten_embedded_base64(input: &str) -> String {
    if !input.contains(";base64,") {
        return input.to_owned();
    }

    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0;

    while i < len {
        if i + 5 <= len && &bytes[i..i + 5] == b"data:" {
            let mut j = i + 5;
            while j < len && is_mime_byte(bytes[j]) {
                j += 1;
            }
            if j > i + 5 && j + 8 <= len && &bytes[j..j + 8] == b";base64," {
                let b64_start = j + 8;
                let mut k = b64_start;
                while k < len && is_base64_byte(bytes[k]) {
                    k += 1;
                }
                if k - b64_start >= 200 {
                    out.push_str("data:...;base64,[omitted]");
                    i = k;
                    continue;
                }
            }
        }

        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

fn is_mime_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'/' | b'+' | b'.' | b'-')
}

fn is_base64_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=')
}

/// Replaces SVG `d="..."` (or `d='...'`) attributes longer than 250 chars with `d="[svg_path_omitted]"`.
fn shorten_long_svg_paths(input: &str) -> String {
    if !input.contains("d=\"") && !input.contains("d='") {
        return input.to_owned();
    }

    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0;

    while i < len {
        if bytes[i] == b'd'
            && i + 2 < len
            && bytes[i + 1] == b'='
            && (bytes[i + 2] == b'"' || bytes[i + 2] == b'\'')
            && (i == 0 || bytes[i - 1].is_ascii_whitespace())
        {
            let quote = bytes[i + 2];
            let val_start = i + 3;
            let mut j = val_start;
            while j < len && bytes[j] != quote {
                j += 1;
            }
            if j < len && j - val_start > 250 {
                out.push_str("d=\"[svg_path_omitted]\"");
                i = j + 1;
                continue;
            }
        }

        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

fn compact_medium(content: &str, display_path: &str) -> String {
    let basic = compact_basic(content);
    let lang = classify_language(display_path);

    match lang {
        LangFamily::Json => {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&basic) {
                if let Ok(minified) = serde_json::to_string(&val) {
                    return minified;
                }
            }
            remove_blank_lines(&basic)
        }
        LangFamily::Prose => basic,
        LangFamily::CStyle { is_css, is_rust } => {
            let stripped = strip_c_style_comments(&basic, is_css, is_rust);
            let no_blanks = remove_blank_lines(&stripped);
            compact_brace_indentation(&no_blanks)
        }
        LangFamily::HashComment {
            keep_indent,
            is_python,
        } => {
            let stripped = strip_hash_comments(&basic, is_python);
            let no_blanks = remove_blank_lines(&stripped);
            if keep_indent {
                no_blanks
            } else {
                compact_brace_indentation(&no_blanks)
            }
        }
        LangFamily::Markup => {
            let stripped = strip_html_comments(&basic);
            remove_blank_lines(&stripped)
        }
        LangFamily::Sql => {
            let stripped = strip_sql_comments(&basic);
            let no_blanks = remove_blank_lines(&stripped);
            collapse_sql_inserts(&no_blanks)
        }
        LangFamily::Other => remove_blank_lines(&basic),
    }
}

fn has_todo_marker(comment: &str) -> bool {
    comment.contains("TODO") || comment.contains("FIXME")
}

/// Checks whether a single quote at `idx` in Rust looks like a char literal (`'a'`, `'\n'`, `'\x7f'`, `'\u{...}'`)
/// rather than a lifetime annotation (`'a`, `'static`).
fn is_rust_char_literal(bytes: &[u8], idx: usize) -> bool {
    let len = bytes.len();
    if idx + 2 >= len {
        return false;
    }
    if bytes[idx + 1] == b'\\' {
        let mut j = idx + 2;
        let limit = (idx + 14).min(len);
        while j < limit {
            if bytes[j] == b'\n' {
                return false;
            }
            if bytes[j] == b'\'' {
                return true;
            }
            if bytes[j] == b'\\' {
                j += 2;
                continue;
            }
            j += 1;
        }
        false
    } else {
        // Regular char literal: `'` + one UTF-8 scalar + `'`
        let rest = &bytes[idx + 1..];
        if let Ok(s) = std::str::from_utf8(rest) {
            if let Some(ch) = s.chars().next() {
                if ch == '\n' || ch == '\'' {
                    return false;
                }
                let next_idx = idx + 1 + ch.len_utf8();
                return next_idx < len && bytes[next_idx] == b'\'';
            }
        }
        false
    }
}

fn strip_c_style_comments(input: &str, is_css: bool, is_rust: bool) -> String {
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0;

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum StrState {
        None,
        Double,
        Single,
        Backtick,
    }
    let mut str_state = StrState::None;

    while i < len {
        let b = bytes[i];

        if str_state != StrState::None {
            if b == b'\\' && i + 1 < len {
                out.push('\\');
                let next_ch = input[i + 1..].chars().next().unwrap();
                out.push(next_ch);
                i += 1 + next_ch.len_utf8();
                continue;
            }
            let ch = input[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
            if (str_state == StrState::Double && b == b'"')
                || (str_state == StrState::Single && b == b'\'')
                || (str_state == StrState::Backtick && b == b'`')
            {
                str_state = StrState::None;
            }
            continue;
        }

        if b == b'"' {
            str_state = StrState::Double;
            out.push('"');
            i += 1;
            continue;
        }
        if b == b'\'' && (!is_rust || is_rust_char_literal(bytes, i)) {
            str_state = StrState::Single;
            out.push('\'');
            i += 1;
            continue;
        }
        if b == b'`' && !is_css && !is_rust {
            str_state = StrState::Backtick;
            out.push('`');
            i += 1;
            continue;
        }

        if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            let mut j = i + 2;
            while j + 1 < len && !(bytes[j] == b'*' && bytes[j + 1] == b'/') {
                j += 1;
            }
            let end = if j + 1 < len { j + 2 } else { len };
            let comment = &input[i..end];
            if has_todo_marker(comment) {
                out.push_str(comment);
            } else if comment.contains('\n') {
                out.push('\n');
            } else if needs_space_separator(&out, bytes.get(end).copied()) {
                out.push(' ');
            }
            i = end;
            continue;
        }

        // Line comment: //... (never cut unquoted protocol URLs like http://, https://, file://)
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'/' && (i == 0 || bytes[i - 1] != b':') {
            let mut j = i + 2;
            while j < len && bytes[j] != b'\n' {
                j += 1;
            }
            let comment = &input[i..j];
            if has_todo_marker(comment) {
                out.push_str(comment);
            }
            i = j;
            continue;
        }

        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

fn needs_space_separator(out: &str, next: Option<u8>) -> bool {
    let prev = out.as_bytes().last().copied();
    matches!(prev, Some(p) if p.is_ascii_alphanumeric() || p == b'_')
        && matches!(next, Some(n) if n.is_ascii_alphanumeric() || n == b'_')
}

fn strip_hash_comments(input: &str, is_python: bool) -> String {
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0;

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum StrState {
        None,
        Double,
        Single,
        TripleDouble,
        TripleSingle,
    }
    let mut str_state = StrState::None;

    while i < len {
        let b = bytes[i];

        if str_state != StrState::None {
            if matches!(str_state, StrState::TripleDouble)
                && i + 2 < len
                && &bytes[i..i + 3] == b"\"\"\""
            {
                out.push_str("\"\"\"");
                i += 3;
                str_state = StrState::None;
                continue;
            }
            if matches!(str_state, StrState::TripleSingle)
                && i + 2 < len
                && &bytes[i..i + 3] == b"'''"
            {
                out.push_str("'''");
                i += 3;
                str_state = StrState::None;
                continue;
            }
            if b == b'\\' && i + 1 < len {
                out.push('\\');
                let next_ch = input[i + 1..].chars().next().unwrap();
                out.push(next_ch);
                i += 1 + next_ch.len_utf8();
                continue;
            }
            let ch = input[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
            if (str_state == StrState::Double && b == b'"')
                || (str_state == StrState::Single && b == b'\'')
            {
                str_state = StrState::None;
            }
            continue;
        }

        if is_python && i + 2 < len && &bytes[i..i + 3] == b"\"\"\"" {
            str_state = StrState::TripleDouble;
            out.push_str("\"\"\"");
            i += 3;
            continue;
        }
        if is_python && i + 2 < len && &bytes[i..i + 3] == b"'''" {
            str_state = StrState::TripleSingle;
            out.push_str("'''");
            i += 3;
            continue;
        }
        if b == b'"' {
            str_state = StrState::Double;
            out.push('"');
            i += 1;
            continue;
        }
        if b == b'\'' {
            str_state = StrState::Single;
            out.push('\'');
            i += 1;
            continue;
        }

        if b == b'#' {
            let mut j = i;
            while j < len && bytes[j] != b'\n' {
                j += 1;
            }
            let comment = &input[i..j];
            if should_keep_hash_comment(comment) {
                out.push_str(comment);
            }
            i = j;
            continue;
        }

        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

fn should_keep_hash_comment(comment: &str) -> bool {
    if has_todo_marker(comment) {
        return true;
    }
    let lower = comment.to_ascii_lowercase();
    lower.starts_with("#!/")
        || lower.starts_with("#region")
        || lower.starts_with("#endregion")
        || lower.starts_with("#include")
        || lower.starts_with("#define")
        || lower.starts_with("#pragma")
}

fn strip_html_comments(input: &str) -> String {
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0;

    while i < len {
        if i + 4 <= len && &bytes[i..i + 4] == b"<!--" {
            let mut j = i + 4;
            while j + 2 < len && &bytes[j..j + 3] != b"-->" {
                j += 1;
            }
            let end = if j + 2 < len { j + 3 } else { len };
            let comment = &input[i..end];
            if has_todo_marker(comment) {
                out.push_str(comment);
            } else if comment.contains('\n') {
                out.push('\n');
            }
            i = end;
            continue;
        }
        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

fn strip_sql_comments(input: &str) -> String {
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut out = String::with_capacity(len);
    let mut i = 0;
    let mut in_single = false;
    let mut in_double = false;

    while i < len {
        let b = bytes[i];
        if in_single {
            if b == b'\'' {
                out.push('\'');
                i += 1;
                if i < len && bytes[i] == b'\'' {
                    out.push('\'');
                    i += 1;
                } else {
                    in_single = false;
                }
                continue;
            }
            if b == b'\\' && i + 1 < len {
                out.push('\\');
                let next_ch = input[i + 1..].chars().next().unwrap();
                out.push(next_ch);
                i += 1 + next_ch.len_utf8();
                continue;
            }
            let ch = input[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
            continue;
        }
        if in_double {
            let ch = input[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
            if b == b'"' {
                in_double = false;
            }
            continue;
        }

        if b == b'\'' {
            in_single = true;
            out.push('\'');
            i += 1;
            continue;
        }
        if b == b'"' {
            in_double = true;
            out.push('"');
            i += 1;
            continue;
        }
        if b == b'-' && i + 1 < len && bytes[i + 1] == b'-' {
            let mut j = i + 2;
            while j < len && bytes[j] != b'\n' {
                j += 1;
            }
            let comment = &input[i..j];
            if has_todo_marker(comment) {
                out.push_str(comment);
            }
            i = j;
            continue;
        }
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            let mut j = i + 2;
            while j + 1 < len && !(bytes[j] == b'*' && bytes[j + 1] == b'/') {
                j += 1;
            }
            let end = if j + 1 < len { j + 2 } else { len };
            let comment = &input[i..end];
            if has_todo_marker(comment) {
                out.push_str(comment);
            } else if comment.contains('\n') {
                out.push('\n');
            }
            i = end;
            continue;
        }

        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

fn collapse_sql_inserts(input: &str) -> String {
    let lines: Vec<&str> = input.split('\n').collect();
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    let mut i = 0;

    while i < lines.len() {
        if is_sql_insert_line(lines[i]) {
            let start = i;
            while i < lines.len() && is_sql_insert_line(lines[i]) {
                i += 1;
            }
            let run_len = i - start;
            if run_len > 5 {
                for line in &lines[start..start + 3] {
                    out.push((*line).to_owned());
                }
                let omitted = run_len - 3;
                out.push(format!("-- [... da rut gon {omitted} dong INSERT]"));
            } else {
                for line in &lines[start..i] {
                    out.push((*line).to_owned());
                }
            }
        } else {
            out.push(lines[i].to_owned());
            i += 1;
        }
    }

    out.join("\n")
}

fn is_sql_insert_line(line: &str) -> bool {
    let trimmed = line.trim_start();
    if trimmed.len() < 11 {
        return false;
    }
    let upper: String = trimmed
        .chars()
        .take(12)
        .map(|c| c.to_ascii_uppercase())
        .collect();
    upper.starts_with("INSERT INTO ") || upper.starts_with("INSERT INTO\t")
}

fn remove_blank_lines(input: &str) -> String {
    input
        .split('\n')
        .map(|l| l.trim_end_matches([' ', '\t']))
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Replaces each 4-space group (or tab) in leading indentation with 1 space.
fn compact_brace_indentation(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for (idx, line) in input.split('\n').enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        let bytes = line.as_bytes();
        let mut pos = 0;
        let mut spaces = 0usize;
        let mut compacted_indent = 0usize;
        while pos < bytes.len() {
            match bytes[pos] {
                b' ' => {
                    spaces += 1;
                    if spaces == 4 {
                        compacted_indent += 1;
                        spaces = 0;
                    }
                    pos += 1;
                }
                b'\t' => {
                    compacted_indent += 1;
                    pos += 1;
                }
                _ => break,
            }
        }
        compacted_indent += spaces;
        for _ in 0..compacted_indent {
            out.push(' ');
        }
        out.push_str(&line[pos..]);
    }
    out
}

fn compact_ultra(content: &str, display_path: &str) -> String {
    if is_critical_config_file(display_path) {
        return compact_medium(content, display_path);
    }

    let lang = classify_language(display_path);
    let ext = Path::new(&file_name_lower(display_path))
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_owned();

    match lang {
        LangFamily::Sql => compact_medium(content, display_path),
        LangFamily::Json => {
            let basic = compact_basic(content);
            let line_count = basic.split('\n').count();
            if line_count > 120 {
                let tightened = compact_brace_indentation(&remove_blank_lines(&basic));
                truncate_middle_lines(&tightened, 60, 20)
            } else {
                compact_medium(content, display_path)
            }
        }
        LangFamily::Prose => {
            let medium = compact_medium(content, display_path);
            truncate_middle_lines(&medium, 60, 20)
        }
        LangFamily::Markup => {
            let medium = compact_medium(content, display_path);
            if matches!(ext.as_str(), "xml" | "html") {
                truncate_middle_lines(&medium, 60, 20)
            } else {
                medium
            }
        }
        LangFamily::Other => {
            let medium = compact_medium(content, display_path);
            if ext == "csv" {
                truncate_middle_lines(&medium, 60, 20)
            } else {
                medium
            }
        }
        LangFamily::HashComment { is_python: true, .. } => {
            let medium = compact_medium(content, display_path);
            fold_python_functions(&medium)
        }
        LangFamily::CStyle { is_css: false, is_rust } => {
            let medium = compact_medium(content, display_path);
            fold_brace_functions(&medium, is_rust)
        }
        _ => compact_medium(content, display_path),
    }
}

fn truncate_middle_lines(input: &str, head: usize, tail: usize) -> String {
    let lines: Vec<&str> = input.split('\n').collect();
    if lines.len() <= 120 || lines.len() <= head + tail {
        return input.to_owned();
    }
    let omitted = lines.len() - head - tail;
    let mut out: Vec<String> = Vec::with_capacity(head + tail + 1);
    for l in &lines[..head] {
        out.push((*l).to_owned());
    }
    out.push(format!("[... da cat {omitted} dong o giua ...]"));
    for l in &lines[lines.len() - tail..] {
        out.push((*l).to_owned());
    }
    out.join("\n")
}

/// Checks whether a header line opens a structural container (class/struct/impl/namespace/etc.)
/// that should stay expanded so methods inside it remain visible.
fn is_container_header(header: &str) -> bool {
    let trimmed = header.trim();
    if trimmed.is_empty() {
        return false;
    }
    // Check keywords as whole tokens before the opening brace
    let tokens: Vec<&str> = trimmed
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|t| !t.is_empty())
        .collect();
    for tok in tokens {
        if matches!(
            tok,
            "class"
                | "struct"
                | "interface"
                | "trait"
                | "impl"
                | "namespace"
                | "mod"
                | "module"
                | "enum"
                | "object"
                | "record"
        ) {
            return true;
        }
    }
    false
}

/// Scans braces outside strings and folds non-container `{ ... }` blocks longer than 10 inner lines.
fn fold_brace_functions(input: &str, is_rust: bool) -> String {
    let lines: Vec<&str> = input.split('\n').collect();
    if lines.len() <= 12 {
        return input.to_owned();
    }

    struct OpenBrace {
        line: usize,
        col: usize,
        is_container: bool,
    }
    struct BlockSpan {
        open_line: usize,
        open_col: usize,
        close_line: usize,
        close_col: usize,
        is_container: bool,
    }

    let mut stack: Vec<OpenBrace> = Vec::new();
    let mut spans: Vec<BlockSpan> = Vec::new();

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum StrState {
        None,
        Double,
        Single,
        Backtick,
    }
    let mut str_state = StrState::None;

    for (line_idx, line) in lines.iter().enumerate() {
        let bytes = line.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let b = bytes[i];
            if str_state != StrState::None {
                if b == b'\\' && i + 1 < bytes.len() {
                    i += 1;
                    // Advance past one full UTF-8 scalar after backslash
                    i += 1;
                    while i < bytes.len() && (bytes[i] & 0xC0) == 0x80 {
                        i += 1;
                    }
                    continue;
                }
                if (str_state == StrState::Double && b == b'"')
                    || (str_state == StrState::Single && b == b'\'')
                    || (str_state == StrState::Backtick && b == b'`')
                {
                    str_state = StrState::None;
                }
                i += 1;
                while i < bytes.len() && (bytes[i] & 0xC0) == 0x80 {
                    i += 1;
                }
                continue;
            }

            if b == b'"' {
                str_state = StrState::Double;
                i += 1;
                continue;
            }
            if b == b'\'' && (!is_rust || is_rust_char_literal(bytes, i)) {
                str_state = StrState::Single;
                i += 1;
                continue;
            }
            if b == b'`' && !is_rust {
                str_state = StrState::Backtick;
                i += 1;
                continue;
            }

            if b == b'{' && line.is_char_boundary(i) {
                let before = line[..i].trim();
                let header_text = if before.is_empty() && line_idx > 0 {
                    lines[line_idx - 1]
                } else {
                    before
                };
                stack.push(OpenBrace {
                    line: line_idx,
                    col: i,
                    is_container: is_container_header(header_text),
                });
            } else if b == b'}' {
                if let Some(open) = stack.pop() {
                    spans.push(BlockSpan {
                        open_line: open.line,
                        open_col: open.col,
                        close_line: line_idx,
                        close_col: i,
                        is_container: open.is_container,
                    });
                }
            }
            i += 1;
        }
    }

    // Select outermost foldable non-container blocks whose inner line count > 10.
    let mut foldable: Vec<&BlockSpan> = spans
        .iter()
        .filter(|s| {
            !s.is_container
                && s.close_line > s.open_line + 1
                && (s.close_line - s.open_line - 1) > 10
        })
        .collect();
    foldable.sort_by(|a, b| {
        a.open_line
            .cmp(&b.open_line)
            .then(b.close_line.cmp(&a.close_line))
    });

    let mut chosen: Vec<&BlockSpan> = Vec::new();
    for s in foldable {
        if let Some(prev) = chosen.last() {
            if s.open_line <= prev.close_line {
                continue;
            }
        }
        chosen.push(s);
    }

    if chosen.is_empty() {
        return input.to_owned();
    }

    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    let mut idx = 0;
    let mut fold_idx = 0;

    while idx < lines.len() {
        if fold_idx < chosen.len() && idx == chosen[fold_idx].open_line {
            let s = chosen[fold_idx];
            let inner_lines = s.close_line - s.open_line - 1;
            let prefix = lines[s.open_line][..s.open_col].trim_end();
            let suffix = lines[s.close_line][s.close_col + 1..].trim_start();
            let mut folded = String::new();
            if prefix.is_empty() {
                let indent: String = lines[s.open_line]
                    .chars()
                    .take_while(|c| *c == ' ' || *c == '\t')
                    .collect();
                folded.push_str(&indent);
            } else {
                folded.push_str(prefix);
                folded.push(' ');
            }
            folded.push_str(&format!("{{ /* ... {inner_lines} dong */ }}"));
            if !suffix.is_empty() {
                folded.push_str(suffix);
            }
            out.push(folded);
            idx = s.close_line + 1;
            fold_idx += 1;
        } else {
            out.push(lines[idx].to_owned());
            idx += 1;
        }
    }

    out.join("\n")
}

fn leading_indent_width(line: &str) -> usize {
    let mut width = 0;
    for b in line.bytes() {
        match b {
            b' ' => width += 1,
            b'\t' => width += 4,
            _ => break,
        }
    }
    width
}

fn fold_python_functions(input: &str) -> String {
    let lines: Vec<&str> = input.split('\n').collect();
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim_start();
        if trimmed.starts_with("def ") || trimmed.starts_with("async def ") {
            let def_indent = leading_indent_width(line);
            let mut sig_end = i;
            out.push(lines[i].to_owned());
            while sig_end + 1 < lines.len() && !lines[sig_end].trim_end().ends_with(':') {
                sig_end += 1;
                out.push(lines[sig_end].to_owned());
            }

            let body_start = sig_end + 1;
            let mut body_end = body_start;
            while body_end < lines.len() {
                let l = lines[body_end];
                if !l.trim().is_empty() && leading_indent_width(l) <= def_indent {
                    break;
                }
                body_end += 1;
            }

            let body_len = body_end.saturating_sub(body_start);
            if body_len > 10 {
                let first_body = lines[body_start];
                let body_indent: String = first_body
                    .chars()
                    .take_while(|c| *c == ' ' || *c == '\t')
                    .collect();
                let first_trim = first_body.trim_start();
                let has_doc = first_trim.starts_with("\"\"\"") || first_trim.starts_with("'''");
                if has_doc {
                    out.push(first_body.to_owned());
                    let remaining = body_len - 1;
                    out.push(format!("{body_indent}# ... {remaining} dong"));
                } else {
                    out.push(format!("{body_indent}# ... {body_len} dong"));
                }
                i = body_end;
                continue;
            }
            i = sig_end + 1;
            continue;
        }

        out.push(line.to_owned());
        i += 1;
    }

    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_collapses_blanks_trims_trailing_and_shortens_base64_and_svg() {
        let b64_payload = "A".repeat(240);
        let svg_path = "M10 10 L20 20 ".repeat(25);
        let input = format!(
            "\n\nconst a = 1;   \r\n\r\n\r\nconst img = \"data:image/png;base64,{b64_payload}\";\t \r\n<path d=\"{svg_path}\" />\r\n\r\n"
        );

        let out = compact_content(&input, "src\\app.js", CompactMode::Basic);
        assert_eq!(
            out,
            "const a = 1;\n\nconst img = \"data:...;base64,[omitted]\";\n<path d=\"[svg_path_omitted]\" />"
        );
    }

    #[test]
    fn medium_strips_comments_safely_preserves_urls_css_hex_python_yaml_indent_and_sql_ddl() {
        let js = r#"
// Header comment
const url = "https://example.com/a//b"; // trailing comment
/* block
   comment */
// TODO: keep this note
function run() {
    const x = 1;
    return url;
}
"#;
        let js_out = compact_content(js, "src\\net.js", CompactMode::Medium);
        assert!(js_out.contains("\"https://example.com/a//b\""));
        assert!(js_out.contains("// TODO: keep this note"));
        assert!(!js_out.contains("Header comment"));
        assert!(!js_out.contains("trailing comment"));
        assert!(!js_out.contains("block"));
        assert!(js_out.contains("\n const x = 1;"));

        let css = "/* remove */\n.btn {\n    color: #fff;\n    background: url(https://cdn.example.com/a.png);\n}\n#main { border: 1px solid #000; }";
        let css_out = compact_content(css, "src\\style.css", CompactMode::Medium);
        assert!(css_out.contains("#fff"));
        assert!(css_out.contains("#main"));
        assert!(css_out.contains("https://cdn.example.com/a.png"));
        assert!(!css_out.contains("remove"));

        let py = "#!/usr/bin/env python3\n# drop comment\ndef greet():\n    x = \"# not comment\"\n    return x\n";
        let py_out = compact_content(py, "app.py", CompactMode::Medium);
        assert!(py_out.starts_with("#!/usr/bin/env python3\n"));
        assert!(!py_out.contains("drop comment"));
        assert!(py_out.contains("\n    x = \"# not comment\""));

        let yml = "# yaml comment\nservices:\n  web:\n    image: nginx # inline\n";
        let yml_out = compact_content(yml, "docker-compose.yml", CompactMode::Medium);
        assert!(!yml_out.contains("yaml comment"));
        assert!(!yml_out.contains("inline"));
        assert!(yml_out.contains("\n  web:\n    image: nginx"));

        let sql = "\
-- schema comment
CREATE TABLE users (id INT PRIMARY KEY, name TEXT);
INSERT INTO users VALUES (1, 'a');
INSERT INTO users VALUES (2, 'b');
INSERT INTO users VALUES (3, 'c');
INSERT INTO users VALUES (4, 'd');
INSERT INTO users VALUES (5, 'e');
INSERT INTO users VALUES (6, 'f');
INSERT INTO users VALUES (7, 'g');
";
        let sql_out = compact_content(sql, "db.sql", CompactMode::Medium);
        assert!(sql_out.contains("CREATE TABLE users (id INT PRIMARY KEY, name TEXT);"));
        assert!(!sql_out.contains("schema comment"));
        assert!(sql_out.contains("INSERT INTO users VALUES (3, 'c');"));
        assert!(!sql_out.contains("INSERT INTO users VALUES (4, 'd');"));
        assert!(sql_out.contains("-- [... da rut gon 4 dong INSERT]"));
    }

    #[test]
    fn ultra_folds_long_function_bodies_and_keeps_containers_and_critical_configs() {
        let mut ts = String::from("import { db } from './db';\nexport class UserService {\n  async loadAll() {\n");
        for i in 1..=14 {
            ts.push_str(&format!("    const step{i} = {i};\n"));
        }
        ts.push_str("    return step14;\n  }\n  ping() {\n    return true;\n  }\n}\n");

        let ts_out = compact_content(&ts, "src\\user.service.ts", CompactMode::Ultra);
        assert!(ts_out.contains("import { db } from './db';"));
        assert!(ts_out.contains("export class UserService {"));
        assert!(ts_out.contains("async loadAll() { /* ... 15 dong */ }"));
        assert!(ts_out.contains("ping() {"));
        assert!(ts_out.contains("return true;"));

        // Critical configs must never be truncated or folded
        let pkg = "{\n  \"name\": \"velctx\",\n  \"version\": \"1.0.0\"\n}\n";
        let pkg_ultra = compact_content(pkg, "package.json", CompactMode::Ultra);
        assert_eq!(pkg_ultra, "{\"name\":\"velctx\",\"version\":\"1.0.0\"}");

        let mut cargo = String::from("[package]\nname = \"velctx\"\n");
        for i in 0..140 {
            cargo.push_str(&format!("k{i} = \"{i}\"\n"));
        }
        let cargo_ultra = compact_content(&cargo, "Cargo.toml", CompactMode::Ultra);
        assert!(!cargo_ultra.contains("da cat"));
        assert!(cargo_ultra.contains("k139 = \"139\""));

        // Python long function folding keeps def and first docstring line
        let mut py = String::from("import os\ndef big_job():\n    \"\"\"Runs job.\"\"\"\n");
        for i in 1..=12 {
            py.push_str(&format!("    v{i} = {i}\n"));
        }
        let py_out = compact_content(&py, "worker.py", CompactMode::Ultra);
        assert!(py_out.contains("import os"));
        assert!(py_out.contains("def big_job():"));
        assert!(py_out.contains("\"\"\"Runs job.\"\"\""));
        assert!(py_out.contains("    # ... 12 dong"));

        // Long non-critical data/text files (> 120 lines) keep 60 head + 20 tail
        let long_csv: String = (1..=140).map(|i| format!("row,{i}\n")).collect();
        let csv_out = compact_content(&long_csv, "data.csv", CompactMode::Ultra);
        assert!(csv_out.contains("row,60"));
        assert!(!csv_out.contains("row,61"));
        assert!(csv_out.contains("[... da cat 60 dong o giua ...]"));
        assert!(csv_out.contains("row,140"));
    }

    #[test]
    fn size_monotonicity_ultra_lt_medium_lt_basic_le_raw() {
        let b64 = "B".repeat(260);
        let mut src = format!(
            "\n\n// Long intro comment\n/* Another comment block */\nimport x from 'y';   \n\n\nconst data = \"data:image/png;base64,{b64}\";\nexport class Demo {{\n    // explain method\n    compute() {{\n"
        );
        for i in 1..=16 {
            src.push_str(&format!("        const v{i} = {i} * 2; // step {i}\n"));
        }
        src.push_str("        return v16;\n    }\n}\n\n\n");

        let raw = compact_content(&src, "demo.ts", CompactMode::Raw);
        let basic = compact_content(&src, "demo.ts", CompactMode::Basic);
        let medium = compact_content(&src, "demo.ts", CompactMode::Medium);
        let ultra = compact_content(&src, "demo.ts", CompactMode::Ultra);

        assert!(
            ultra.len() < medium.len() && medium.len() < basic.len() && basic.len() <= raw.len(),
            "expected ultra ({}) < medium ({}) < basic ({}) <= raw ({})",
            ultra.len(),
            medium.len(),
            basic.len(),
            raw.len()
        );
    }

    #[test]
    fn handles_vietnamese_and_emoji_utf8_safely_across_all_compact_modes() {
        let mut src = String::from(
            "// Ghi chú tiếng Việt có đ, Đ, ư, ơ và emoji 🚀\nexport function xửLýĐườngDẫn() {\n  const p = \"C:\\đường\\đăng_nhập\";\n",
        );
        for i in 1..=12 {
            src.push_str(&format!("  const biến{i} = \"đoạn chữ thứ {i} 💡\"; // chú thích đ\n"));
        }
        src.push_str("  return p;\n}\n");

        for mode in [
            CompactMode::Raw,
            CompactMode::Basic,
            CompactMode::Medium,
            CompactMode::Ultra,
        ] {
            let out = compact_content(&src, "src\\vn.ts", mode);
            assert!(out.contains("xửLýĐườngDẫn"));
        }
    }
}
