//! # OPTS OMSI `.kennz` files (`opts-omsi-kennz`)
//!
//! Reader for the number-plate pattern lists (`Vehicles/*/*.kennz`, 2 files in the 2026-11-27
//! installation, byte-identical). The format is a line-based record file: one record per line,
//! CRLF line ends (the last line may have none), each record a fixed layout of one marker byte,
//! a two-character code field, a brace, and a number followed by a one- or two-letter code.
//!
//! What the reader establishes from the structure only: the record layout above, the typed
//! fields of each record. What the fields *mean* is not decided here; the spec page
//! `docs/src/formats/kennz.md` marks that ❓.
//!
//! Synthetic fixtures only (ADR-0002): the tests build their input in code.

#![warn(missing_docs)]
#![deny(unsafe_code)]

mod record;

use record::parse_record;
use thiserror::Error;

/// The file extension this crate is for, without the dot.
pub const EXTENSION: &str = "kennz";

/// The brace that follows the code field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Brace {
    /// `{` (0x7B).
    Open,
    /// `}` (0x7D).
    Close,
}

/// One record: one line of the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KennzRecord {
    /// 1-based line number.
    pub line: usize,
    /// The two-character code field as written. Each character is an ASCII letter or a space.
    /// Its meaning is ❓ in the spec.
    pub code: String,
    /// The brace after the code field.
    pub brace: Brace,
    /// The number (one to nine digits; 2 or 3 digits in the sample).
    pub number: u32,
    /// The one- or two-letter code after the number, as written.
    pub suffix: String,
}

/// A parsed `.kennz` file: its records in file order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KennzFile {
    /// Every record, in file order.
    pub records: Vec<KennzRecord>,
}

/// Why a byte sequence is not a readable `.kennz` file.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum KennzError {
    /// The input holds no bytes but whitespace.
    #[error("the file is empty")]
    Empty,
    /// The bytes are not in the single-byte encoding the format uses: a byte order mark, a NUL
    /// byte, or a byte outside printable ASCII after the marker.
    #[error("line {line}: not the expected encoding: {reason}")]
    Encoding {
        /// 1-based line number (1 for a byte order mark).
        line: usize,
        /// What was found.
        reason: &'static str,
    },
    /// A line is not a complete record: wrong marker, missing field, or extra text. A file cut
    /// off inside a record has this shape.
    #[error("line {line}: {reason}")]
    Record {
        /// 1-based line number.
        line: usize,
        /// What is wrong with the line.
        reason: &'static str,
    },
}

/// Parses the bytes of one `.kennz` file.
///
/// Lines end at LF; one CR before it is removed. A final line without a line end is read as a
/// record. Every line must be a complete record; a blank line is an error, since the sample has
/// none. The format has no end marker, so a file cut off at a line boundary parses.
///
/// # Errors
/// See [`KennzError`].
pub fn parse(bytes: &[u8]) -> Result<KennzFile, KennzError> {
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Err(KennzError::Empty);
    }
    if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        return Err(KennzError::Encoding {
            line: 1,
            reason: "UTF-16 byte order mark",
        });
    }
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Err(KennzError::Encoding {
            line: 1,
            reason: "UTF-8 byte order mark",
        });
    }

    let mut lines: Vec<&[u8]> = bytes.split(|&b| b == b'\n').collect();
    if lines.last().is_some_and(|last| last.is_empty()) {
        lines.pop();
    }

    let mut records = Vec::with_capacity(lines.len());
    for (index, raw) in lines.into_iter().enumerate() {
        let line = index + 1;
        let body = raw.strip_suffix(b"\r").unwrap_or(raw);
        records.push(parse_record(body, line)?);
    }
    Ok(KennzFile { records })
}
