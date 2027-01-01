//! # OPTS OMSI `.sichtbar` and `.unsichtbar` files (`opts-omsi-sichtbar`)
//!
//! Reader for the visible and invisible spline variants (6 files in the 2026-11-27 installation:
//! three pairs next to a plain `.sli` file). Spec: `docs/src/formats/sichtbar.md`. Reader: OPTS-123.
//!
//! The format is a keyword-block text file, the same shape as the `.sli` text it sits beside:
//! `[keyword]` on its own line, values on the following lines, CRLF line ends, UTF-8, a credit
//! line before the first keyword. The block scan and the text decoding come from
//! `opts-omsi-scan`. Both extensions have the same structure, so one reader covers them; the
//! extension is carried as the typed [`Visibility`] field, not inferred from the content.
//!
//! What the reader establishes from the structure only: keyword names, their order, and the
//! values of each block typed by shape. What the keywords *mean* (in particular the meaning of
//! `[matl_alpha]`) is not decided here; the spec page marks that as open.
//!
//! Synthetic fixtures only (ADR-0002): the tests build their input in code.

#![warn(missing_docs)]
#![deny(unsafe_code)]

use opts_omsi_scan::{decode_bytes, scan_blocks};
use thiserror::Error;

/// The extension of the visible variant, without the dot.
pub const EXTENSION: &str = "sichtbar";

/// The extension of the invisible variant, without the dot.
pub const EXTENSION_INVISIBLE: &str = "unsichtbar";

/// Which variant a file is, taken from its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Visibility {
    /// A `.sichtbar` file ("visible").
    Visible,
    /// A `.unsichtbar` file ("invisible").
    Invisible,
}

impl Visibility {
    /// The variant for a file extension, without the dot, ignoring ASCII case. `None` for any
    /// other extension.
    #[must_use]
    pub fn from_extension(extension: &str) -> Option<Self> {
        if extension.eq_ignore_ascii_case(EXTENSION) {
            Some(Self::Visible)
        } else if extension.eq_ignore_ascii_case(EXTENSION_INVISIBLE) {
            Some(Self::Invisible)
        } else {
            None
        }
    }

    /// The extension of this variant, without the dot.
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Visible => EXTENSION,
            Self::Invisible => EXTENSION_INVISIBLE,
        }
    }
}

/// One value line of a keyword block, typed by its shape.
#[derive(Debug, Clone, PartialEq)]
pub enum SichtbarValue {
    /// A line that is a whole number.
    Integer(i64),
    /// A line that is a number with a decimal point.
    Decimal(f64),
    /// Any other line, kept as written (trimmed); a file name or a word.
    Text(String),
}

/// One keyword block: its keyword, its position and its value lines.
#[derive(Debug, Clone, PartialEq)]
pub struct SichtbarBlock {
    /// The keyword in lower case, without brackets (`"matl_alpha"`).
    pub keyword: String,
    /// 1-based line number of the keyword line.
    pub line: usize,
    /// The value lines in file order. Empty for a bare keyword.
    pub values: Vec<SichtbarValue>,
}

/// A parsed `.sichtbar` or `.unsichtbar` file: its variant and its keyword blocks in file order.
#[derive(Debug, Clone, PartialEq)]
pub struct SichtbarFile {
    /// The variant, from the extension the caller passed to [`parse`].
    pub visibility: Visibility,
    /// Every keyword block, in file order. A keyword may appear more than once.
    pub blocks: Vec<SichtbarBlock>,
}

impl SichtbarFile {
    /// The first block with this keyword. The lookup ignores ASCII case.
    #[must_use]
    pub fn get(&self, keyword: &str) -> Option<&SichtbarBlock> {
        let key = keyword.to_ascii_lowercase();
        self.blocks.iter().find(|b| b.keyword == key)
    }
}

/// Why a byte sequence is not a readable `.sichtbar` or `.unsichtbar` file.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SichtbarError {
    /// The input holds no bytes but whitespace.
    #[error("the file is empty")]
    Empty,
    /// The bytes are not the single-byte or UTF-8 text the format uses: a UTF-16 byte order mark
    /// or a NUL byte (binary, or UTF-16 without a mark). None of the six installed files is like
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

/// Parses the bytes of one `.sichtbar` or `.unsichtbar` file.
///
/// `visibility` is the variant of the file, as the caller got it from the extension. Encoding is
/// detected as in `opts-omsi-scan`, but a UTF-16 mark or a NUL byte is an
/// [`SichtbarError::Encoding`]. Text before the first keyword (the credit line) is ignored.
/// Indented lines are comments and are not values. Blank lines are skipped. A line cut off inside
/// a keyword is an error; a file cut off at a line boundary parses, because the format has no
/// end marker.
///
/// # Errors
/// See [`SichtbarError`].
pub fn parse(bytes: &[u8], visibility: Visibility) -> Result<SichtbarFile, SichtbarError> {
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Err(SichtbarError::Empty);
    }
    if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        return Err(SichtbarError::Encoding {
            reason: "UTF-16 byte order mark",
        });
    }
    if bytes.contains(&0) {
        return Err(SichtbarError::Encoding { reason: "NUL byte" });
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
                .ok_or(SichtbarError::UnterminatedKeyword { line: line_no })?;
            if inner.is_empty() || !inner.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                return Err(SichtbarError::BadKeyword { line: line_no });
            }
        }
        cleaned.push(line.to_string());
    }

    let blocks = scan_blocks(&cleaned.join("\n"));
    if blocks.is_empty() {
        return Err(SichtbarError::NoKeyword);
    }
    let blocks = blocks
        .into_iter()
        .map(|b| SichtbarBlock {
            keyword: b.keyword,
            line: b.line_number,
            values: b.parameters.iter().map(|v| classify(v)).collect(),
        })
        .collect();
    Ok(SichtbarFile { visibility, blocks })
}

/// Types one value line by its shape. Whole numbers first, then numbers with one point, else text.
fn classify(value: &str) -> SichtbarValue {
    if let Ok(i) = value.parse::<i64>() {
        return SichtbarValue::Integer(i);
    }
    let decimal_shape = value.contains('.')
        && value
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == '-')
        && value.matches('.').count() == 1;
    if decimal_shape {
        if let Ok(f) = value.parse::<f64>() {
            return SichtbarValue::Decimal(f);
        }
    }
    SichtbarValue::Text(value.to_string())
}
