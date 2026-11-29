//! The keyword-text family: UTF-8 text with one `[surface]` block whose value is one integer.
//!
//! Layout observed in all 33 installed files: optional blank lines, indented comment lines, a
//! blank line, then `[surface]` and one integer line (6 or 8 in the installation). The keyword
//! rule is the one of `opts-omsi-scan`. The meaning of the value is ❓ in the spec.

use opts_omsi_scan::parse_keyword;

use crate::RraError;

/// A parsed keyword-text `.rra` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurfaceFile {
    /// The integer under `[surface]`. Installed values are 6 and 8; their meaning is not known.
    pub value: i64,
    /// 1-based line number of the `[surface]` keyword.
    pub line: usize,
    /// Number of indented comment lines before the block.
    pub comment_lines: usize,
}

/// Parses the bytes of a keyword-text `.rra` file.
///
/// A UTF-8 byte order mark is stripped. Other encodings are an error. Indented lines are
/// comments and blank lines are skipped. The file must hold exactly one `[surface]` keyword with
/// exactly one integer value line after it.
///
/// # Errors
/// [`RraError::Encoding`] for non-UTF-8 bytes, [`RraError::Text`] for a line outside the shape,
/// [`RraError::MissingValue`] if the file ends before the value.
pub fn parse_text(bytes: &[u8]) -> Result<SurfaceFile, RraError> {
    let body = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let text = std::str::from_utf8(body).map_err(|_| RraError::Encoding {
        reason: "not UTF-8 text",
    })?;

    let mut comment_lines = 0;
    let mut keyword_line: Option<usize> = None;
    let mut value: Option<i64> = None;
    for (index, raw) in text.split('\n').enumerate() {
        let line_no = index + 1;
        let line = raw.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        if line.starts_with(' ') || line.starts_with('\t') {
            comment_lines += 1;
            continue;
        }
        if line.starts_with('[') {
            if keyword_line.is_some() {
                return Err(RraError::Text {
                    line: line_no,
                    reason: "a second keyword line",
                });
            }
            let name = parse_keyword(line.trim_end()).ok_or(RraError::Text {
                line: line_no,
                reason: "a keyword line that does not end with `]`",
            })?;
            if !name.eq_ignore_ascii_case("surface") {
                return Err(RraError::Text {
                    line: line_no,
                    reason: "a keyword other than [surface]",
                });
            }
            keyword_line = Some(line_no);
            continue;
        }
        if keyword_line.is_none() {
            return Err(RraError::Text {
                line: line_no,
                reason: "a value line before the keyword",
            });
        }
        if value.is_some() {
            return Err(RraError::Text {
                line: line_no,
                reason: "a second value line",
            });
        }
        value = Some(line.trim().parse::<i64>().map_err(|_| RraError::Text {
            line: line_no,
            reason: "the value is not an integer",
        })?);
    }

    let line = keyword_line.ok_or(RraError::Text {
        line: 0,
        reason: "no [surface] keyword",
    })?;
    let value = value.ok_or(RraError::MissingValue)?;
    Ok(SurfaceFile {
        value,
        line,
        comment_lines,
    })
}
