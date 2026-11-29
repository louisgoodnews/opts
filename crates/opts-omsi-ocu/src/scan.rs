//! Text preparation and block scanning: encoding checks, keyword lines, list closure.

use crate::error::OcuError;
use crate::model::OcuBlock;
use opts_omsi_scan::{decode_bytes, scan_blocks};

/// The keywords that open a list closed by `[end]`.
const LIST_KEYWORDS: [&str; 4] = ["number_tour", "type_tour", "types_prefered", "onlytypes"];

/// Checks the encoding and the keyword lines, then returns the keyword blocks in file order.
pub(crate) fn scan(bytes: &[u8]) -> Result<Vec<OcuBlock>, OcuError> {
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Err(OcuError::Empty);
    }
    if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        return Err(OcuError::Encoding {
            reason: "UTF-16 byte order mark",
        });
    }
    if bytes.contains(&0) {
        return Err(OcuError::Encoding { reason: "NUL byte" });
    }
    let cleaned = clean_lines(&decode_bytes(bytes))?;
    let raw = scan_blocks(&cleaned.join("\n"));
    if raw.is_empty() {
        return Err(OcuError::NoKeyword);
    }
    let blocks: Vec<OcuBlock> = raw
        .into_iter()
        .map(|b| OcuBlock {
            keyword: b.keyword,
            line: b.line_number,
            values: b.parameters,
        })
        .collect();
    check_lists_closed(&blocks)?;
    Ok(blocks)
}

/// Checks every keyword line and blanks the comment (indented) lines, so the line numbers stay the
/// file's own.
fn clean_lines(text: &str) -> Result<Vec<String>, OcuError> {
    let mut cleaned = Vec::new();
    for (index, raw) in text.split('\n').enumerate() {
        let line_no = index + 1;
        let line = raw.trim_end_matches('\r');
        if line.starts_with(' ') || line.starts_with('\t') {
            cleaned.push(String::new());
            continue;
        }
        let trimmed = line.trim_end();
        if trimmed.starts_with('[') {
            let inner = trimmed
                .strip_prefix('[')
                .and_then(|rest| rest.strip_suffix(']'))
                .ok_or(OcuError::UnterminatedKeyword { line: line_no })?;
            if inner.is_empty() || !inner.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                return Err(OcuError::BadKeyword { line: line_no });
            }
        }
        cleaned.push(line.to_string());
    }
    Ok(cleaned)
}

/// Every list keyword must be followed directly by `[end]`.
fn check_lists_closed(blocks: &[OcuBlock]) -> Result<(), OcuError> {
    for (index, block) in blocks.iter().enumerate() {
        let is_list = LIST_KEYWORDS.contains(&block.keyword.as_str());
        let next = blocks.get(index + 1).map(|b| b.keyword.as_str());
        if is_list && next != Some("end") {
            return Err(OcuError::UnterminatedList {
                keyword: block.keyword.clone(),
                line: block.line,
            });
        }
    }
    Ok(())
}
