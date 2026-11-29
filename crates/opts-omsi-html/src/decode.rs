//! Encoding of the file bytes: UTF-8 (optionally with a BOM) or UTF-16 with a byte order mark.

use crate::HtmlError;

/// Decodes the bytes: UTF-8 (BOM stripped), or UTF-16 with a byte order mark.
pub(crate) fn decode(bytes: &[u8]) -> Result<String, HtmlError> {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return decode_utf8(rest);
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        return decode_utf16(rest, u16::from_le_bytes);
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        return decode_utf16(rest, u16::from_be_bytes);
    }
    if bytes.contains(&0) {
        return Err(HtmlError::Encoding {
            reason: "NUL byte without a UTF-16 byte order mark",
        });
    }
    decode_utf8(bytes)
}

fn decode_utf8(bytes: &[u8]) -> Result<String, HtmlError> {
    std::str::from_utf8(bytes)
        .map(str::to_string)
        .map_err(|_| HtmlError::Encoding {
            reason: "not UTF-8 (single-byte text such as CP1252 or ISO-8859-1)",
        })
}

fn decode_utf16(bytes: &[u8], unit: fn([u8; 2]) -> u16) -> Result<String, HtmlError> {
    if !bytes.len().is_multiple_of(2) {
        return Err(HtmlError::Encoding {
            reason: "odd byte count in UTF-16 text",
        });
    }
    let units = bytes.chunks_exact(2).map(|c| unit([c[0], c[1]]));
    char::decode_utf16(units)
        .collect::<Result<String, _>>()
        .map_err(|_| HtmlError::Encoding {
            reason: "invalid UTF-16 surrogate pair",
        })
}
