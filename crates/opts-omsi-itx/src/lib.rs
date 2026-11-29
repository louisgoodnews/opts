//! # OPTS OMSI `.itx` files (`opts-omsi-itx`)
//!
//! Reader for the texture download lists (`Texture/…itx`, 10 files in the 2026-11-27
//! installation, 126 entries in total). The format is line-based text: each entry is two lines,
//! a source URL and a destination path with backslashes, and entries are separated by one blank
//! line. Line ends are CRLF in every installed file. Spec: `docs/src/formats/itx.md`.
//!
//! What the reader establishes from the structure only: the entries, their order, and the line
//! each one starts on. What the list is *for* is not decided here (the spec marks that ❓).
//!
//! Synthetic fixtures only (ADR-0002): the tests build their input in code.

#![warn(missing_docs)]
#![deny(unsafe_code)]

use thiserror::Error;

/// The file extension this crate is for, without the dot.
pub const EXTENSION: &str = "itx";

/// One entry: a source URL and the destination path it is saved to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItxEntry {
    /// The source URL, as written (`http://…`).
    pub url: String,
    /// The destination path as written, with `\` separators, relative to the installation.
    pub path: String,
    /// 1-based line number of the URL line.
    pub line: usize,
}

/// A parsed `.itx` file: its entries in file order. An empty file has no entries.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ItxFile {
    /// Every entry, in file order.
    pub entries: Vec<ItxEntry>,
}

/// Why a byte sequence is not a readable `.itx` file.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ItxError {
    /// The bytes are not the UTF-8 (or ASCII) text the format uses: a UTF-16 byte order mark, a
    /// NUL byte, or a byte sequence that is not valid UTF-8. None of the 10 installed files is
    /// like this.
    #[error("not text in the expected encoding: {reason}")]
    Encoding {
        /// What was found.
        reason: &'static str,
    },
    /// A line where a URL is expected does not start with `http://` or contains whitespace.
    #[error("line {line}: expected a source URL")]
    UrlExpected {
        /// 1-based line number.
        line: usize,
    },
    /// A URL line is not followed by a path line: the file ends after the URL, or the next line
    /// is blank or another URL. A file cut off between the two lines has this shape.
    #[error("line {line}: a source URL has no destination path")]
    MissingPath {
        /// 1-based line number of the missing path line.
        line: usize,
    },
    /// A destination line is empty after its URL, has no `\`, or holds control characters.
    #[error("line {line}: the destination is not a backslash path")]
    BadPath {
        /// 1-based line number.
        line: usize,
    },
}

/// Parses the bytes of one `.itx` file.
///
/// The input must be UTF-8 (ASCII is a subset). A UTF-16 byte order mark, a NUL byte or invalid
/// UTF-8 is an [`ItxError::Encoding`]. Line ends may be CRLF or LF. Blank lines are skipped
/// wherever an entry may start, so a zero-byte file (one of the 10 installed files) parses to no
/// entries. The format has no end marker, so a file cut off at an entry boundary parses; a file
/// cut off inside an entry is an error.
///
/// # Errors
/// See [`ItxError`].
pub fn parse(bytes: &[u8]) -> Result<ItxFile, ItxError> {
    if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        return Err(ItxError::Encoding {
            reason: "UTF-16 byte order mark",
        });
    }
    if bytes.contains(&0) {
        return Err(ItxError::Encoding { reason: "NUL byte" });
    }
    let text = std::str::from_utf8(bytes).map_err(|_| ItxError::Encoding {
        reason: "not valid UTF-8",
    })?;

    let mut lines = text
        .split('\n')
        .enumerate()
        .map(|(index, raw)| (index + 1, raw.strip_suffix('\r').unwrap_or(raw)))
        .peekable();

    let mut entries = Vec::new();
    while let Some((line, url)) = lines.next() {
        if url.trim().is_empty() {
            continue;
        }
        if !url.starts_with("http://") || url.chars().any(char::is_whitespace) {
            return Err(ItxError::UrlExpected { line });
        }
        let (path_line, path) = match lines.next() {
            Some(next) => next,
            None => return Err(ItxError::MissingPath { line: line + 1 }),
        };
        if path.trim().is_empty() || path.starts_with("http://") {
            return Err(ItxError::MissingPath { line: path_line });
        }
        if !path.contains('\\') || path.starts_with('\\') || path.chars().any(char::is_control) {
            return Err(ItxError::BadPath { line: path_line });
        }
        entries.push(ItxEntry {
            url: url.to_owned(),
            path: path.to_owned(),
            line,
        });
    }
    Ok(ItxFile { entries })
}
