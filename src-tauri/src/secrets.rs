use crate::encoding::read_text_file;
use crate::exporter::ExportFileEntry;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecretFinding {
    pub full_path: String,
    pub display_path: String,
    pub line_number: usize,
    pub secret_type: String,
    pub masked_preview: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SecretSpan {
    start: usize,
    end: usize,
    line_number: usize,
    secret_type: &'static str,
    masked_preview: String,
}

pub fn scan_content(full_path: &str, display_path: &str, content: &str) -> Vec<SecretFinding> {
    find_secret_spans(content)
        .into_iter()
        .map(|span| SecretFinding {
            full_path: full_path.to_owned(),
            display_path: display_path.to_owned(),
            line_number: span.line_number,
            secret_type: span.secret_type.to_owned(),
            masked_preview: span.masked_preview,
        })
        .collect()
}

pub fn scan_files_for_secrets(files: &[ExportFileEntry]) -> Vec<SecretFinding> {
    let mut findings = Vec::new();
    for entry in files {
        let Ok(content) = read_text_file(Path::new(&entry.full_path)) else {
            continue;
        };
        findings.extend(scan_content(&entry.full_path, &entry.display_path, &content));
    }
    findings
}

/// Replaces only detected secret values with `[REDACTED:<TYPE>]`, keeping surrounding code intact.
pub fn redact_secrets(content: &str) -> String {
    let spans = find_secret_spans(content);
    if spans.is_empty() {
        return content.to_owned();
    }

    let mut out = String::with_capacity(content.len());
    let mut cursor = 0usize;
    for span in spans {
        if span.start < cursor
            || span.end > content.len()
            || !content.is_char_boundary(span.start)
            || !content.is_char_boundary(span.end)
        {
            continue;
        }
        out.push_str(&content[cursor..span.start]);
        out.push_str("[REDACTED:");
        out.push_str(span.secret_type);
        out.push(']');
        cursor = span.end;
    }
    out.push_str(&content[cursor..]);
    out
}

/// Safely masks any UTF-8 string using character iterators (never byte slicing).
pub fn mask_preview(value: &str, secret_type: &str) -> String {
    if secret_type == "PRIVATE_KEY" {
        return "-----BEGIN ... PRIVATE KEY-----".into();
    }
    let count = value.chars().count();
    if count >= 10 {
        let head: String = value.chars().take(4).collect();
        let mut tail_chars: Vec<char> = value.chars().rev().take(4).collect();
        tail_chars.reverse();
        let tail: String = tail_chars.into_iter().collect();
        format!("{head}...{tail}")
    } else if count >= 6 {
        let head: String = value.chars().take(2).collect();
        let mut tail_chars: Vec<char> = value.chars().rev().take(2).collect();
        tail_chars.reverse();
        let tail: String = tail_chars.into_iter().collect();
        format!("{head}...{tail}")
    } else {
        "***".into()
    }
}

fn safe_slice(s: &str, start: usize, end: usize) -> Option<&str> {
    if start <= end
        && end <= s.len()
        && s.is_char_boundary(start)
        && s.is_char_boundary(end)
    {
        Some(&s[start..end])
    } else {
        None
    }
}

/// Advances byte index past one complete UTF-8 scalar starting at `idx`.
fn next_char_index(bytes: &[u8], idx: usize) -> usize {
    if idx >= bytes.len() {
        return bytes.len();
    }
    let mut next = idx + 1;
    while next < bytes.len() && (bytes[next] & 0xC0) == 0x80 {
        next += 1;
    }
    next
}

fn find_secret_spans(content: &str) -> Vec<SecretSpan> {
    let mut spans = Vec::new();
    let line_starts = build_line_starts(content);

    scan_private_key_blocks(content, &line_starts, &mut spans);
    scan_known_prefixes(content, &line_starts, &mut spans);
    scan_bearer_headers(content, &line_starts, &mut spans);
    scan_connection_passwords(content, &line_starts, &mut spans);
    scan_sensitive_assignments(content, &line_starts, &mut spans);

    // Sort by earliest start, then specificity, then longest span
    spans.sort_by(|a, b| {
        a.start
            .cmp(&b.start)
            .then_with(|| priority_rank(a.secret_type).cmp(&priority_rank(b.secret_type)))
            .then_with(|| b.end.cmp(&a.end))
    });

    let mut merged: Vec<SecretSpan> = Vec::with_capacity(spans.len());
    for span in spans {
        if let Some(prev) = merged.last() {
            if span.start < prev.end {
                continue;
            }
        }
        merged.push(span);
    }
    merged
}

fn priority_rank(secret_type: &str) -> u8 {
    match secret_type {
        "PRIVATE_KEY" => 0,
        "GOOGLE_API_KEY" | "AQ_API_KEY" | "CLOUDFLARE_TOKEN" | "GITHUB_TOKEN" | "GITHUB_PAT"
        | "API_SECRET_KEY" | "SLACK_TOKEN" => 1,
        "BEARER_TOKEN" | "DB_PASSWORD" => 2,
        _ => 3,
    }
}

fn build_line_starts(content: &str) -> Vec<usize> {
    let mut starts = vec![0usize];
    for (idx, b) in content.bytes().enumerate() {
        if b == b'\n' {
            starts.push(idx + 1);
        }
    }
    starts
}

fn line_number_at(line_starts: &[usize], byte_offset: usize) -> usize {
    match line_starts.binary_search(&byte_offset) {
        Ok(i) => i + 1,
        Err(i) => i,
    }
}

fn is_placeholder_value(val: &str) -> bool {
    let trimmed = val.trim();
    if trimmed.is_empty() {
        return true;
    }
    if trimmed.starts_with("[REDACTED:")
        || trimmed.starts_with("${")
        || trimmed.starts_with("{{")
        || trimmed.starts_with('<')
        || trimmed.starts_with('%')
        || trimmed.starts_with('$')
    {
        return true;
    }

    let lower = trimmed.to_ascii_lowercase();
    const PLACEHOLDERS: &[&str] = &[
        "your_api_key",
        "your-api-key",
        "your_secret",
        "your-secret",
        "your_token",
        "your-token",
        "your_password",
        "your-password",
        "example",
        "changeme",
        "change_me",
        "placeholder",
        "dummy",
        "sample",
        "fake_",
        "test_key",
        "insert_",
        "replace_",
        "xxxx",
        "000000",
        "111111",
    ];
    if PLACEHOLDERS.iter().any(|p| lower.contains(p))
        || lower == "12345678"
        || lower == "password123"
    {
        return true;
    }

    // Reject single repeated character runs like "aaaaaaaaaaaa"
    let mut chars = trimmed.chars();
    if let Some(first) = chars.next() {
        if chars.all(|c| c == first) {
            return true;
        }
    }
    false
}

fn scan_private_key_blocks(content: &str, line_starts: &[usize], out: &mut Vec<SecretSpan>) {
    let mut search_from = 0usize;
    while let Some(tail) = safe_slice(content, search_from, content.len()) {
        let Some(rel_start) = tail.find("-----BEGIN ") else {
            break;
        };
        let start = search_from + rel_start;
        let line_end = content[start..]
            .find('\n')
            .map(|o| start + o)
            .unwrap_or(content.len());
        let header = &content[start..line_end];

        if header.contains("PRIVATE KEY-----") {
            let end = if let Some(rel_end_hdr) = content[line_end..].find("-----END ") {
                let end_hdr_start = line_end + rel_end_hdr;
                let end_hdr_line_end = content[end_hdr_start..]
                    .find('\n')
                    .map(|o| end_hdr_start + o)
                    .unwrap_or(content.len());
                if content[end_hdr_start..end_hdr_line_end].contains("PRIVATE KEY-----") {
                    end_hdr_line_end
                } else {
                    line_end
                }
            } else {
                line_end
            };

            out.push(SecretSpan {
                start,
                end,
                line_number: line_number_at(line_starts, start),
                secret_type: "PRIVATE_KEY",
                masked_preview: mask_preview("", "PRIVATE_KEY"),
            });
            search_from = end;
        } else {
            search_from = line_end;
        }
    }
}

struct PrefixRule {
    prefix: &'static [u8],
    min_body: usize,
    secret_type: &'static str,
    allow_dash: bool,
    allow_underscore: bool,
}

const PREFIX_RULES: &[PrefixRule] = &[
    PrefixRule {
        prefix: b"AIza",
        min_body: 20,
        secret_type: "GOOGLE_API_KEY",
        allow_dash: true,
        allow_underscore: true,
    },
    PrefixRule {
        prefix: b"AQ.",
        min_body: 20,
        secret_type: "AQ_API_KEY",
        allow_dash: true,
        allow_underscore: true,
    },
    PrefixRule {
        prefix: b"cfut_",
        min_body: 16,
        secret_type: "CLOUDFLARE_TOKEN",
        allow_dash: true,
        allow_underscore: true,
    },
    PrefixRule {
        prefix: b"cfat_",
        min_body: 16,
        secret_type: "CLOUDFLARE_TOKEN",
        allow_dash: true,
        allow_underscore: true,
    },
    PrefixRule {
        prefix: b"github_pat_",
        min_body: 20,
        secret_type: "GITHUB_PAT",
        allow_dash: false,
        allow_underscore: true,
    },
    PrefixRule {
        prefix: b"ghp_",
        min_body: 20,
        secret_type: "GITHUB_TOKEN",
        allow_dash: false,
        allow_underscore: false,
    },
    PrefixRule {
        prefix: b"sk-",
        min_body: 20,
        secret_type: "API_SECRET_KEY",
        allow_dash: true,
        allow_underscore: true,
    },
];

fn scan_known_prefixes(content: &str, line_starts: &[usize], out: &mut Vec<SecretSpan>) {
    let bytes = content.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;

    while i < len {
        // Known prefixes are strictly ASCII; skip non-ASCII UTF-8 scalars cleanly
        if bytes[i] >= 0x80 {
            i = next_char_index(bytes, i);
            continue;
        }

        let prev_ok = i == 0 || !is_word_or_dash(bytes[i - 1]);
        if prev_ok {
            // Slack tokens: xox[baprs]-[A-Za-z0-9-]{10,}
            if i + 5 < len
                && &bytes[i..i + 3] == b"xox"
                && matches!(bytes[i + 3], b'b' | b'a' | b'p' | b'r' | b's')
                && bytes[i + 4] == b'-'
            {
                let body_start = i + 5;
                let mut end = body_start;
                while end < len && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'-') {
                    end += 1;
                }
                if end - body_start >= 10 {
                    if let Some(val) = safe_slice(content, i, end) {
                        if !is_placeholder_value(val) {
                            out.push(SecretSpan {
                                start: i,
                                end,
                                line_number: line_number_at(line_starts, i),
                                secret_type: "SLACK_TOKEN",
                                masked_preview: mask_preview(val, "SLACK_TOKEN"),
                            });
                            i = end;
                            continue;
                        }
                    }
                }
            }

            let mut matched = false;
            for rule in PREFIX_RULES {
                let p_len = rule.prefix.len();
                if i + p_len <= len && &bytes[i..i + p_len] == rule.prefix {
                    let body_start = i + p_len;
                    let mut end = body_start;
                    while end < len
                        && is_token_body_byte(bytes[end], rule.allow_dash, rule.allow_underscore)
                    {
                        end += 1;
                    }
                    if end - body_start >= rule.min_body {
                        if let Some(val) = safe_slice(content, i, end) {
                            if !is_placeholder_value(val) {
                                out.push(SecretSpan {
                                    start: i,
                                    end,
                                    line_number: line_number_at(line_starts, i),
                                    secret_type: rule.secret_type,
                                    masked_preview: mask_preview(val, rule.secret_type),
                                });
                                i = end;
                                matched = true;
                                break;
                            }
                        }
                    }
                }
            }
            if matched {
                continue;
            }
        }

        i += 1;
    }
}

fn is_word_or_dash(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

fn is_token_body_byte(b: u8, allow_dash: bool, allow_underscore: bool) -> bool {
    b.is_ascii_alphanumeric() || (allow_dash && b == b'-') || (allow_underscore && b == b'_')
}

fn scan_bearer_headers(content: &str, line_starts: &[usize], out: &mut Vec<SecretSpan>) {
    let bytes = content.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;

    while i + 13 <= len {
        if bytes[i] >= 0x80 {
            i = next_char_index(bytes, i);
            continue;
        }
        if !bytes[i..i + 13].eq_ignore_ascii_case(b"authorization") {
            i += 1;
            continue;
        }
        if i > 0 && is_word_or_dash(bytes[i - 1]) {
            i += 1;
            continue;
        }

        let mut p = i + 13;
        while p < len && matches!(bytes[p], b' ' | b'\t' | b'"' | b'\'') {
            p += 1;
        }
        if p >= len || bytes[p] != b':' {
            i += 13;
            continue;
        }
        p += 1;
        while p < len && matches!(bytes[p], b' ' | b'\t' | b'"' | b'\'') {
            p += 1;
        }
        if p + 6 > len || !bytes[p..p + 6].eq_ignore_ascii_case(b"bearer") {
            i = p;
            continue;
        }
        p += 6;
        if p >= len || !matches!(bytes[p], b' ' | b'\t') {
            i = p;
            continue;
        }
        while p < len && matches!(bytes[p], b' ' | b'\t') {
            p += 1;
        }

        let tok_start = p;
        while p < len && is_bearer_byte(bytes[p]) {
            p += 1;
        }
        if p - tok_start >= 16 {
            if let Some(tok) = safe_slice(content, tok_start, p) {
                if !is_placeholder_value(tok) {
                    out.push(SecretSpan {
                        start: tok_start,
                        end: p,
                        line_number: line_number_at(line_starts, tok_start),
                        secret_type: "BEARER_TOKEN",
                        masked_preview: mask_preview(tok, "BEARER_TOKEN"),
                    });
                }
            }
        }
        i = p;
    }
}

fn is_bearer_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'~' | b'+' | b'/' | b'=' | b'-')
}

fn scan_connection_passwords(content: &str, line_starts: &[usize], out: &mut Vec<SecretSpan>) {
    let bytes = content.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;

    while i < len {
        if bytes[i] >= 0x80 {
            i = next_char_index(bytes, i);
            continue;
        }

        // Compare on `&[u8]` (never `&str` byte-index slices) so UTF-8 boundaries can never panic.
        let key_len = if i + 9 <= len
            && bytes[i..i + 8].eq_ignore_ascii_case(b"password")
            && bytes[i + 8] == b'='
        {
            8
        } else if i + 4 <= len
            && bytes[i..i + 3].eq_ignore_ascii_case(b"pwd")
            && bytes[i + 3] == b'='
        {
            3
        } else {
            i += 1;
            continue;
        };

        let prev_ok = i == 0 || (!bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_');
        if !prev_ok {
            i += 1;
            continue;
        }

        let val_start = i + key_len + 1;
        // Skip quoted or whitespace-separated assignment here; handled by scan_sensitive_assignments
        if val_start < len && matches!(bytes[val_start], b'"' | b'\'' | b'`' | b' ' | b'\t') {
            i = val_start;
            continue;
        }

        let mut end = val_start;
        while end < len {
            let b = bytes[end];
            if matches!(
                b,
                b';' | b' ' | b'\t' | b'\n' | b'\r' | b'"' | b'\'' | b'`' | b'>' | b')'
            ) {
                break;
            }
            end = next_char_index(bytes, end);
        }

        if let Some(val) = safe_slice(content, val_start, end) {
            if val.chars().count() >= 6
                && val.is_ascii()
                && !is_placeholder_value(val)
                && !looks_like_code_expr(val)
            {
                out.push(SecretSpan {
                    start: val_start,
                    end,
                    line_number: line_number_at(line_starts, val_start),
                    secret_type: "DB_PASSWORD",
                    masked_preview: mask_preview(val, "DB_PASSWORD"),
                });
                i = end;
                continue;
            }
        }
        i = end.max(val_start);
    }
}

fn looks_like_code_expr(val: &str) -> bool {
    val.contains('(')
        || val.contains(')')
        || val.contains('[')
        || val.contains(']')
        || val.starts_with("http://")
        || val.starts_with("https://")
}

fn scan_sensitive_assignments(content: &str, line_starts: &[usize], out: &mut Vec<SecretSpan>) {
    let len = content.len();

    for (line_idx, &line_start) in line_starts.iter().enumerate() {
        let line_end = if line_idx + 1 < line_starts.len() {
            line_starts[line_idx + 1].saturating_sub(1)
        } else {
            len
        };
        let Some(line) = safe_slice(content, line_start, line_end) else {
            continue;
        };
        let lbytes = line.as_bytes();

        let mut i = 0usize;
        while i < lbytes.len() {
            if lbytes[i] >= 0x80 {
                i = next_char_index(lbytes, i);
                continue;
            }
            if !lbytes[i].is_ascii_alphabetic() && lbytes[i] != b'_' {
                i += 1;
                continue;
            }
            let ident_start = i;
            while i < lbytes.len()
                && (lbytes[i].is_ascii_alphanumeric() || lbytes[i] == b'_' || lbytes[i] == b'-')
            {
                i += 1;
            }
            let Some(ident) = safe_slice(line, ident_start, i) else {
                continue;
            };
            if !is_sensitive_key_name(ident) {
                continue;
            }

            let mut p = i;
            if p < lbytes.len() && matches!(lbytes[p], b'"' | b'\'') {
                p += 1;
            }
            while p < lbytes.len() && matches!(lbytes[p], b' ' | b'\t') {
                p += 1;
            }
            if p >= lbytes.len() || !matches!(lbytes[p], b'=' | b':') {
                continue;
            }
            if lbytes[p] == b'=' && p + 1 < lbytes.len() && lbytes[p + 1] == b'=' {
                continue;
            }
            p += 1;
            while p < lbytes.len() && matches!(lbytes[p], b' ' | b'\t') {
                p += 1;
            }
            if p >= lbytes.len() {
                continue;
            }

            let (val_rel_start, val_rel_end, is_quoted) =
                if matches!(lbytes[p], b'"' | b'\'' | b'`') {
                    let quote = lbytes[p];
                    let vstart = p + 1;
                    let mut vend = vstart;
                    while vend < lbytes.len() && lbytes[vend] != quote {
                        if lbytes[vend] == b'\\' && vend + 1 < lbytes.len() {
                            vend = next_char_index(lbytes, vend + 1);
                            continue;
                        }
                        vend = next_char_index(lbytes, vend);
                    }
                    if vend >= lbytes.len() {
                        continue;
                    }
                    (vstart, vend, true)
                } else {
                    let vstart = p;
                    let mut vend = vstart;
                    while vend < lbytes.len()
                        && !matches!(lbytes[vend], b' ' | b'\t' | b',' | b';' | b'#' | b'\r')
                    {
                        vend = next_char_index(lbytes, vend);
                    }
                    (vstart, vend, false)
                };

            let Some(val) = safe_slice(line, val_rel_start, val_rel_end) else {
                continue;
            };
            if is_likely_secret_assignment_value(val, is_quoted) {
                let abs_start = line_start + val_rel_start;
                let abs_end = line_start + val_rel_end;
                out.push(SecretSpan {
                    start: abs_start,
                    end: abs_end,
                    line_number: line_idx + 1,
                    secret_type: "SECRET_VALUE",
                    masked_preview: mask_preview(val, "SECRET_VALUE"),
                });
                i = val_rel_end;
            }
        }
    }
}

fn is_sensitive_key_name(ident: &str) -> bool {
    let lower = ident.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "api_key"
            | "apikey"
            | "api-key"
            | "secret"
            | "secret_key"
            | "secret-key"
            | "client_secret"
            | "client-secret"
            | "access_token"
            | "access-token"
            | "auth_token"
            | "auth-token"
            | "token"
            | "password"
            | "passwd"
            | "db_password"
            | "db_pass"
            | "private_key"
    ) || lower.ends_with("_api_key")
        || lower.ends_with("_secret")
        || lower.ends_with("_token")
        || lower.ends_with("_password")
}

fn is_likely_secret_assignment_value(val: &str, is_quoted: bool) -> bool {
    // Real API keys/tokens/secrets in code are ASCII without whitespace; skip localized Unicode prose
    if !val.is_ascii() || val.len() < 16 || val.contains(char::is_whitespace) {
        return false;
    }
    if is_placeholder_value(val) || looks_like_code_expr(val) {
        return false;
    }
    if !is_quoted && (val.contains('.') || val.contains("::") || val.contains('/')) {
        return false;
    }
    if val.contains('\\') || val.starts_with('/') || val.starts_with("./") {
        return false;
    }

    let has_upper = val.bytes().any(|b| b.is_ascii_uppercase());
    let has_lower = val.bytes().any(|b| b.is_ascii_lowercase());
    let has_digit = val.bytes().any(|b| b.is_ascii_digit());
    let has_sym = val
        .bytes()
        .any(|b| !b.is_ascii_alphanumeric() && b.is_ascii_graphic());
    let classes = (has_upper as u8) + (has_lower as u8) + (has_digit as u8) + (has_sym as u8);

    classes >= 2 || (val.len() >= 24 && val.bytes().all(|b| b.is_ascii_hexdigit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_known_api_keys_private_keys_and_db_passwords() {
        // Synthesize fake test tokens dynamically so static scanners do not mistake test fixtures for live keys
        let google = format!("{}{}", "AIza", "Sy9kLmN2pQrStUvWxYz7aBcDeFgH8xQp");
        let aq = format!("{}{}", "AQ.", "AbCdEfGhIjKlMnOpQrStUvWxYz");
        let cf = format!("{}{}", "cfut_", "9AbCdEfGhIjKlMnOpQrStUv");
        let gh = format!("{}{}", "ghp_", "9a8b7c6d5e4f3g2h1i0jKLMNOPQR");
        let sk = format!("{}{}", "sk-", "proj9a8b7c6d5e4f3g2h1i0jKLMN");
        let slack = format!("{}{}", "xoxb-", "94837261524-abcdefghij");
        let pem = "-----BEGIN RSA PRIVATE KEY-----\nMIIEowIBAAKCAQEAtesT\n-----END RSA PRIVATE KEY-----";
        let sample = format!(
            "const g = \"{google}\";\nconst a = \"{aq}\";\nconst c = \"{cf}\";\nconst h = \"{gh}\";\nconst s = \"{sk}\";\nconst sl = \"{slack}\";\nconst cs = \"Server=localhost;User Id=sa;Password=MyRealDbPass!99;Database=app;\";\n{pem}\n"
        );

        let spans = find_secret_spans(&sample);
        let types: Vec<&str> = spans.iter().map(|s| s.secret_type).collect();
        assert!(types.contains(&"GOOGLE_API_KEY"));
        assert!(types.contains(&"AQ_API_KEY"));
        assert!(types.contains(&"CLOUDFLARE_TOKEN"));
        assert!(types.contains(&"GITHUB_TOKEN"));
        assert!(types.contains(&"API_SECRET_KEY"));
        assert!(types.contains(&"SLACK_TOKEN"));
        assert!(types.contains(&"DB_PASSWORD"));
        assert!(types.contains(&"PRIVATE_KEY"));

        // Masked previews must never expose full secrets
        for span in &spans {
            assert!(!span.masked_preview.contains(&google));
            assert!(!span.masked_preview.contains(&aq));
            assert!(!span.masked_preview.contains(&cf));
            assert!(!span.masked_preview.contains(&gh));
            assert!(!span.masked_preview.contains(&sk));
            assert!(!span.masked_preview.contains(&slack));
            assert!(!span.masked_preview.contains("MyRealDbPass!99"));
        }
    }

    #[test]
    fn avoids_false_positives_on_placeholders_and_normal_strings() {
        let safe = r#"
const api_key = "your_api_key_here";
const token = "example_token_1234567890";
const secret = "short";
const password = "Password must be at least 8 characters";
const envVal = process.env.API_KEY;
const conn = "Server=localhost;Password=changeme;Database=dev;";
const auth = "Authorization: Bearer xxxxxxxxxxxxxxxxxxxx";
"#;
        let spans = find_secret_spans(safe);
        assert!(
            spans.is_empty(),
            "expected no false positives, got: {spans:?}"
        );
    }

    #[test]
    fn redact_secrets_replaces_only_secret_values_and_keeps_surrounding_code() {
        let gh = format!("{}{}", "ghp_", "A1b2C3d4E5f6G7h8I9j0K1l2");
        let bearer = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9_RealToken99";
        let input = format!(
            "const token = \"{gh}\";\nconst hdr = \"Authorization: Bearer {bearer}\";\nconst ok = 42;\n"
        );

        let redacted = redact_secrets(&input);
        assert!(redacted.contains("const token = \"[REDACTED:GITHUB_TOKEN]\";"));
        assert!(redacted.contains("const hdr = \"Authorization: Bearer [REDACTED:BEARER_TOKEN]\";"));
        assert!(redacted.contains("const ok = 42;"));
        assert!(!redacted.contains(&gh));
        assert!(!redacted.contains(bearer));
    }

    #[test]
    fn handles_vietnamese_utf8_boundaries_without_panic() {
        // Reproduces exact crash: 'đ' at bytes 10..12 inside short/medium Vietnamese lines
        let repro_exact = "0123456789đặng";
        assert!(scan_content("repro.txt", "repro.txt", repro_exact).is_empty());

        let gh = format!("{}{}", "ghp_", "XyZ9876543210abcdefghijKLM");
        let sample = format!(
            concat!(
                "// Đường dẫn đặc biệt có chữ đ và Đ ở biên byte 10..12\n",
                "const password = \"đăng nhập đường dẫn hệ thống\";\n",
                "const token = \"đây là đoạn chữ tiếng Việt dài không phải khóa\";\n",
                "const rawPath = \"C:\\đường\\tệp\\đăng_nhập\";\n",
                "const conn = \"Server=localhost;Password=địa_chỉ_mật_khẩu;Database=vi;\";\n",
                "const hdr = \"Authorization: Bearer đoạn_văn_tiếng_việt_dài_không_lỗi\";\n",
                "const realKey = \"{gh}\"; // khóa thật cạnh chữ đ\n"
            ),
            gh = gh
        );

        let findings = scan_content("vn.ts", "src\\vn.ts", &sample);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].secret_type, "GITHUB_TOKEN");

        let redacted = redact_secrets(&sample);
        assert!(redacted.contains("const realKey = \"[REDACTED:GITHUB_TOKEN]\";"));
        assert!(redacted.contains("đăng nhập đường dẫn hệ thống"));
        assert!(redacted.contains("Password=địa_chỉ_mật_khẩu"));

        // Verify mask_preview on Vietnamese strings across boundary lengths (6..=14 chars/bytes)
        for s in [
            "đ",
            "đăng",
            "đăngnhập",
            "đườngdẫn10",
            "đườngdẫn11k",
            "đườngdẫn12ký",
            "ĐỗVănƯTiếngViệt",
        ] {
            let masked = mask_preview(s, "SECRET_VALUE");
            assert!(!masked.is_empty());
        }
    }
}
