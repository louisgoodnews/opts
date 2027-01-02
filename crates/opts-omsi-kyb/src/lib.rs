//! # OPTS OMSI `.kyb` files (`opts-omsi-kyb`)
//!
//! Reader for the keyboard key-name tables (`Inputs/*.kyb`, 2 files in the 2026-11-27
//! installation, one per interface language). The format is line-based, not keyword-block: each
//! line is a whole-number index, a tab, and a display name; lines end in CRLF.
//!
//! What the reader establishes from the structure only: the index and the name of each line, in
//! file order. The indices are probably DirectInput scan codes, open as Q-03 in the spec page
//! `docs/src/formats/kyb.md`; the reader does not interpret them. The decoding (UTF-8, or CP1252 as a fallback)
//! comes from `opts-omsi-scan`.
//!
//! Synthetic fixtures only (ADR-0002): the tests build their input in code.

#![warn(missing_docs)]
#![deny(unsafe_code)]

use opts_omsi_scan::decode_bytes;
use thiserror::Error;

/// The file extension this crate is for, without the dot.
pub const EXTENSION: &str = "kyb";

/// One line of a `.kyb` file: a key index and its display name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KybEntry {
    /// The whole-number index at the start of the line.
    pub index: u32,
    /// The display name after the tab, as written (not trimmed).
    pub name: String,
    /// 1-based line number.
    pub line: usize,
}

/// A parsed `.kyb` file: its entries in file order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KybFile {
    /// Every line, in file order. The installed files list the indices in ascending order with
    /// gaps; the reader does not require either.
    pub entries: Vec<KybEntry>,
}

impl KybFile {
    /// The first entry with this index.
    #[must_use]
    pub fn get(&self, index: u32) -> Option<&KybEntry> {
        self.entries.iter().find(|e| e.index == index)
    }
}

/// Why a byte sequence is not a readable `.kyb` file.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum KybError {
    /// The input holds no bytes.
    #[error("the file is empty")]
    Empty,
    /// The bytes are not the single-byte or UTF-8 text the format uses: a UTF-16 byte order mark
    /// or a NUL byte.
    #[error("not text in the expected encoding: {reason}")]
    Encoding {
        /// What was found.
        reason: &'static str,
    },
    /// The last line has no line break. A file cut off mid-line has this shape, and so does a
    /// file cut off at the end of a line before its CRLF.
    #[error("the file does not end with a line break (cut off?)")]
    Truncated,
    /// A line has no tab between its index and its name.
    #[error("line {line}: no tab between the index and the name")]
    MissingTab {
        /// 1-based line number.
        line: usize,
    },
    /// The text before the tab is not a whole number.
    #[error("line {line}: the index is not a whole number")]
    BadIndex {
        /// 1-based line number.
        line: usize,
    },
    /// The name after the tab is empty.
    #[error("line {line}: the name is empty")]
    EmptyName {
        /// 1-based line number.
        line: usize,
    },
}

/// Parses the bytes of one `.kyb` file.
///
/// Encoding is detected as in `opts-omsi-scan` (UTF-8, else CP1252), but a UTF-16 mark or a NUL
/// byte is an [`KybError::Encoding`]. Every line must end in a line break, which is the last
/// check: all 2 installed files end every line in CRLF, so a missing final break means the file
/// was cut off.
///
/// # Errors
/// See [`KybError`].
pub fn parse(bytes: &[u8]) -> Result<KybFile, KybError> {
    if bytes.is_empty() {
        return Err(KybError::Empty);
    }
    if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        return Err(KybError::Encoding {
            reason: "UTF-16 byte order mark",
        });
    }
    if bytes.contains(&0) {
        return Err(KybError::Encoding { reason: "NUL byte" });
    }
    if !bytes.ends_with(b"\n") {
        return Err(KybError::Truncated);
    }
    let text = decode_bytes(bytes);

    // The final line break ends the last line; it does not start an empty one.
    let body = text.strip_suffix('\n').unwrap_or(&text);
    let mut entries = Vec::new();
    for (index, raw) in body.split('\n').enumerate() {
        let line_no = index + 1;
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let (number, name) = line
            .split_once('\t')
            .ok_or(KybError::MissingTab { line: line_no })?;
        let index_value = number
            .parse::<u32>()
            .map_err(|_| KybError::BadIndex { line: line_no })?;
        if name.is_empty() {
            return Err(KybError::EmptyName { line: line_no });
        }
        entries.push(KybEntry {
            index: index_value,
            name: name.to_string(),
            line: line_no,
        });
    }
    Ok(KybFile { entries })
}
