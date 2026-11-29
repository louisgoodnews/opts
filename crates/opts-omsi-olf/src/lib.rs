//! # OPTS OMSI `.olf` files (`opts-omsi-olf`)
//!
//! Reader for `.olf` language string tables. Spec: `docs/src/formats/text/misc-types.md`
//! (section `.olf`). Census: 42 files in the installation; see that page for the counts and
//! the evidence tags.
//!
//! ## Layout (observed, 🟡 draft)
//!
//! - Text, not keyword-based: there are no `[keyword]` blocks, so the keyword scanner of
//!   `opts-omsi-scan` does not apply.
//! - Encoding: UTF-16LE with a BOM, UTF-8 without a BOM, or Windows-1252 (see [`decode_text`]).
//! - Lines end in CRLF.
//! - The first non-comment line is the header: a three-letter upper-case language code in the
//!   first tab-separated field, followed by further tab-separated fields (❓ meaning unverified).
//! - Every other non-blank line is a row: the first tab-separated field is the key and the rest
//!   are values. A line starting with an apostrophe is a comment (❓ the rule is inferred from
//!   the files, not from the game).
//!
//! No content of the installation is kept in this crate; the tests build their own fixtures.

#![warn(missing_docs)]
#![deny(unsafe_code)]

mod decode;

pub use decode::decode_text;

/// The file extension this crate is for, without the dot.
pub const EXTENSION: &str = "olf";

/// A parsed `.olf` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OlfFile {
    /// The language code from the header line (for example `DEU`).
    pub language_code: String,
    /// The header line's fields after the language code. ❓ Meaning unverified; in 34 of the 40
    /// parsed files there is one such field.
    pub header_fields: Vec<String>,
    /// The rows, in file order.
    pub rows: Vec<OlfRow>,
    /// The number of comment lines (lines starting with an apostrophe) that were skipped.
    pub comment_lines: usize,
}

/// One row of an `.olf` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OlfRow {
    /// The 1-based line number in the decoded text.
    pub line: usize,
    /// The first tab-separated field. May be empty (❓ meaning unverified).
    pub key: String,
    /// The remaining tab-separated fields. Empty when the line has no tab.
    pub values: Vec<String>,
}

/// Errors from [`parse`] and [`decode_text`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OlfError {
    /// The bytes are not valid in the encoding their BOM or content implies.
    Encoding {
        /// The byte offset of the first bad unit.
        offset: usize,
        /// What was wrong.
        reason: &'static str,
    },
    /// The file has a UTF-16 BOM but an odd number of bytes after it: the file was cut in the
    /// middle of a code unit.
    Truncated {
        /// The number of bytes after the BOM.
        byte_len: usize,
    },
    /// The decoded text contains a control character other than TAB, CR or LF. The file is
    /// binary, or it is not an `.olf` file.
    BinaryContent {
        /// The character offset in the decoded text.
        offset: usize,
    },
    /// There is no header line: the first non-comment, non-blank line does not start with a
    /// three-letter upper-case code.
    MissingLanguageCode {
        /// The 1-based line number of the first non-comment, non-blank line, or 0 if none exists.
        line: usize,
    },
}

impl std::fmt::Display for OlfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Encoding { offset, reason } => {
                write!(f, "invalid text encoding at byte {offset}: {reason}")
            }
            Self::Truncated { byte_len } => {
                write!(
                    f,
                    "UTF-16 text has an odd byte count ({byte_len}): truncated"
                )
            }
            Self::BinaryContent { offset } => {
                write!(f, "control character at offset {offset}: not a text file")
            }
            Self::MissingLanguageCode { line } => {
                write!(f, "no language code header (first content line {line})")
            }
        }
    }
}

impl std::error::Error for OlfError {}

/// Parses the bytes of an `.olf` file.
///
/// # Errors
///
/// Returns [`OlfError`] when the bytes are not decodable text, contain binary content, or have
/// no language code header. Never panics on any input.
pub fn parse(bytes: &[u8]) -> Result<OlfFile, OlfError> {
    let text = decode_text(bytes)?;
    if let Some((offset, _)) = text
        .char_indices()
        .find(|&(_, c)| c.is_control() && !matches!(c, '\t' | '\r' | '\n'))
    {
        return Err(OlfError::BinaryContent { offset });
    }

    let mut header: Option<(String, Vec<String>)> = None;
    let mut rows = Vec::new();
    let mut comment_lines = 0;
    let mut first_content_line = 0;

    for (index, raw) in text.split('\n').enumerate() {
        let line_no = index + 1;
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if line.is_empty() {
            continue;
        }
        if line.starts_with('\'') {
            comment_lines += 1;
            continue;
        }
        if first_content_line == 0 {
            first_content_line = line_no;
        }
        let mut fields = line.split('\t');
        let first = fields.next().unwrap_or_default();
        if header.is_none() {
            if !is_language_code(first) {
                return Err(OlfError::MissingLanguageCode {
                    line: first_content_line,
                });
            }
            header = Some((first.to_owned(), fields.map(str::to_owned).collect()));
            continue;
        }
        rows.push(OlfRow {
            line: line_no,
            key: first.to_owned(),
            values: fields.map(str::to_owned).collect(),
        });
    }

    let Some((language_code, header_fields)) = header else {
        return Err(OlfError::MissingLanguageCode { line: 0 });
    };
    Ok(OlfFile {
        language_code,
        header_fields,
        rows,
        comment_lines,
    })
}

/// Whether a header field is a three-letter upper-case ASCII code.
fn is_language_code(field: &str) -> bool {
    field.len() == 3 && field.bytes().all(|b| b.is_ascii_uppercase())
}
