//! # OPTS OMSI `.oop` files (`opts-omsi-oop`)
//!
//! Reader for the option presets (`option_presets/…`, 75 files in the 2026-11-27 installation).
//! The format is a keyword-block text file (`[keyword]` on its own line, values on the following
//! lines, indented lines are comments, CRLF line ends). The block scan and the text decoding come
//! from `opts-omsi-scan`.
//!
//! What the reader establishes from the structure only: keyword names, the order of the blocks,
//! the values of each block as typed by their shape. What the keywords *mean* is not decided here;
//! the spec page `docs/src/formats/text/misc-types.md` marks that ❓.
//!
//! Synthetic fixtures only (ADR-0002): the tests build their input in code.

#![warn(missing_docs)]
#![deny(unsafe_code)]

use opts_omsi_scan::{decode_bytes, scan_blocks};
use thiserror::Error;

/// The file extension this crate is for, without the dot.
pub const EXTENSION: &str = "oop";

/// One value line of a keyword block, typed by its shape.
///
/// The shapes are the ones observed in the installation: integers (`0`, `60`, `-1`), decimals
/// (`0.75`) and everything else as text (words, and paths with `\` or `/`).
#[derive(Debug, Clone, PartialEq)]
pub enum OopValue {
    /// A line that is a whole number.
    Integer(i64),
    /// A line that is a number with a decimal point.
    Decimal(f64),
    /// Any other line, kept as written (trimmed); a path, a word or a name.
    Text(String),
}

/// One keyword block: its keyword, its position and its value lines.
#[derive(Debug, Clone, PartialEq)]
pub struct OopSetting {
    /// The keyword in lower case, without brackets (`"last_map"`).
    pub keyword: String,
    /// 1-based line number of the keyword line.
    pub line: usize,
    /// The value lines in file order. Empty for a bare flag.
    pub values: Vec<OopValue>,
}

/// A parsed `.oop` file: its keyword blocks in file order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OopFile {
    /// Every keyword block, in file order. A keyword may appear more than once; none does in
    /// the installation.
    pub settings: Vec<OopSetting>,
}

impl OopFile {
    /// The first block with this keyword. The lookup ignores ASCII case.
    #[must_use]
    pub fn get(&self, keyword: &str) -> Option<&OopSetting> {
        let key = keyword.to_ascii_lowercase();
        self.settings.iter().find(|s| s.keyword == key)
    }
}

/// Why a byte sequence is not a readable `.oop` file.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum OopError {
    /// The input holds no bytes but whitespace.
    #[error("the file is empty")]
    Empty,
    /// The bytes are not the single-byte or UTF-8 text the format uses: a UTF-16 byte order mark
    /// or a NUL byte (binary, or UTF-16 without a mark). None of the 75 installed files is like
    /// this.
    #[error("not text in the expected encoding: {reason}")]
    Encoding {
        /// What was found.
        reason: &'static str,
    },
    /// A line starts with `[` but does not end with `]`. A file cut off inside a keyword line
    /// has this shape.
    #[error("line {line}: a keyword line does not end with `]`")]
    UnterminatedKeyword {
        /// 1-based line number.
        line: usize,
    },
    /// A bracketed name holds something other than ASCII letters, digits and `_`, or is empty.
    #[error("line {line}: the bracketed name is not a keyword")]
    BadKeyword {
        /// 1-based line number.
        line: usize,
    },
    /// The text holds no keyword line at all.
    #[error("the file has no keyword line")]
    NoKeyword,
}

/// Parses the bytes of one `.oop` file.
///
/// Encoding is detected as in `opts-omsi-scan` (UTF-8 with a BOM stripped, else CP1252), but a
/// UTF-16 mark or a NUL byte is an [`OopError::Encoding`]. Indented lines are comments and are
/// not values. Blank lines are skipped. A line cut off inside a keyword is an error; a file cut
/// off at a line boundary parses, because the format has no end marker.
///
/// # Errors
/// See [`OopError`].
pub fn parse(bytes: &[u8]) -> Result<OopFile, OopError> {
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Err(OopError::Empty);
    }
    if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        return Err(OopError::Encoding {
            reason: "UTF-16 byte order mark",
        });
    }
    if bytes.contains(&0) {
        return Err(OopError::Encoding { reason: "NUL byte" });
    }
    let text = decode_bytes(bytes);

    // Comments (indented lines) become blank lines, so the line numbers stay the file's own.
    // The scanner skips blank lines and would otherwise read the comments as values.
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
                .ok_or(OopError::UnterminatedKeyword { line: line_no })?;
            if inner.is_empty() || !inner.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                return Err(OopError::BadKeyword { line: line_no });
            }
        }
        cleaned.push(line.to_string());
    }

    let blocks = scan_blocks(&cleaned.join("\n"));
    if blocks.is_empty() {
        return Err(OopError::NoKeyword);
    }
    let settings = blocks
        .into_iter()
        .map(|b| OopSetting {
            keyword: b.keyword,
            line: b.line_number,
            values: b.parameters.iter().map(|v| classify(v)).collect(),
        })
        .collect();
    Ok(OopFile { settings })
}

/// Types one value line by its shape. Whole numbers first, then numbers with a point, else text.
fn classify(value: &str) -> OopValue {
    if let Ok(i) = value.parse::<i64>() {
        return OopValue::Integer(i);
    }
    let decimal_shape = value.contains('.')
        && value
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == '-')
        && value.matches('.').count() == 1;
    if decimal_shape {
        if let Ok(f) = value.parse::<f64>() {
            return OopValue::Decimal(f);
        }
    }
    OopValue::Text(value.to_string())
}
