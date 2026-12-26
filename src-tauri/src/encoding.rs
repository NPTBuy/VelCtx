use encoding_rs::Encoding;
use std::fs::File;
use std::io::Read;
use std::path::Path;

pub const BINARY_PROBE_BYTES: usize = 8192;

/// Detects binary content by scanning for NUL bytes, while preserving UTF-16 BOM text files.
pub fn is_binary_sample(sample: &[u8]) -> bool {
    if sample.len() >= 2 {
        // UTF-16 LE BOM (FF FE), exclude UTF-32 LE BOM (FF FE 00 00)
        if sample[0] == 0xFF && sample[1] == 0xFE {
            if sample.len() >= 4 && sample[2] == 0x00 && sample[3] == 0x00 {
                return true;
            }
            return false;
        }
        if sample[0] == 0xFE && sample[1] == 0xFF {
            return false;
        }
    }
    sample.contains(&0u8)
}

/// Decodes UTF-8 / UTF-16 LE / UTF-16 BE (with BOM auto-detection) and normalizes line endings to LF.
pub fn decode_text_bytes(bytes: &[u8]) -> String {
    let raw = if let Some((encoding, bom_len)) = Encoding::for_bom(bytes) {
        let (cow, _) = encoding.decode_without_bom_handling(&bytes[bom_len..]);
        cow.into_owned()
    } else if let Ok(valid_utf8) = std::str::from_utf8(bytes) {
        valid_utf8.to_owned()
    } else {
        let (cow, _, _) = encoding_rs::UTF_8.decode(bytes);
        cow.into_owned()
    };

    if raw.contains('\r') {
        raw.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        raw
    }
}

pub fn probe_file_sample(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut file = File::open(path)?;
    let mut buf = vec![0u8; BINARY_PROBE_BYTES];
    let n = file.read(&mut buf)?;
    buf.truncate(n);
    Ok(buf)
}

pub fn read_text_file(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("ERR_FILE_READ: {e}"))?;
    Ok(decode_text_bytes(&bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_null_byte_as_binary_but_allows_utf16_bom_vietnamese() {
        let binary_bytes = b"PNG\x89\x00\x01\x02hello";
        assert!(is_binary_sample(binary_bytes));

        let vietnamese = "Xin chào VelCtx, kiểm tra tiếng Việt: ăâđêôơư!";
        let mut utf16_le = vec![0xFFu8, 0xFEu8];
        for unit in vietnamese.encode_utf16() {
            utf16_le.extend_from_slice(&unit.to_le_bytes());
        }

        assert!(!is_binary_sample(&utf16_le));
        assert_eq!(decode_text_bytes(&utf16_le), vietnamese);
    }

    #[test]
    fn decodes_utf16_be_and_utf8_bom_cleanly() {
        let sample = "Dòng 1\r\nDòng 2";
        let mut utf16_be = vec![0xFEu8, 0xFFu8];
        for unit in sample.encode_utf16() {
            utf16_be.extend_from_slice(&unit.to_be_bytes());
        }
        assert!(!is_binary_sample(&utf16_be));
        assert_eq!(decode_text_bytes(&utf16_be), "Dòng 1\nDòng 2");

        let mut utf8_bom = vec![0xEFu8, 0xBBu8, 0xBFu8];
        utf8_bom.extend_from_slice(sample.as_bytes());
        assert_eq!(decode_text_bytes(&utf8_bom), "Dòng 1\nDòng 2");
    }
}
