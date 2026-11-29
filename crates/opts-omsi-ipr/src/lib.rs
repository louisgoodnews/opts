//! # OPTS OMSI `.ipr` files (`opts-omsi-ipr`)
//!
//! Reader for the `.ipr` files that sit next to the `.itx` texture lists under `Texture/`
//! (10 files in the 2026-11-27 installation; two of them are empty). The format is line-based,
//! not a keyword-block file: CRLF line ends, blank lines between records, and one HTTP-date
//! (RFC 1123, `Mon, 23 Jul 2018 17:49:43 GMT` form) per non-blank line. No keyword lines.
//!
//! What the reader establishes from the structure only: the date values, typed, with their line
//! numbers. What the dates *mean* is not decided here: the spec page `docs/src/formats/ipr.md`
//! records that as an open question.
//!
//! Synthetic fixtures only (ADR-0002): the tests build their input in code.

#![warn(missing_docs)]
#![deny(unsafe_code)]

use thiserror::Error;

mod date;
use date::parse_http_date;

/// The file extension this crate is for, without the dot.
pub const EXTENSION: &str = "ipr";

/// The day name of an HTTP date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weekday {
    /// Monday.
    Mon,
    /// Tuesday.
    Tue,
    /// Wednesday.
    Wed,
    /// Thursday.
    Thu,
    /// Friday.
    Fri,
    /// Saturday.
    Sat,
    /// Sunday.
    Sun,
}

/// One HTTP-date (RFC 1123 form, always `GMT`), typed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HttpDate {
    /// The day name as written; checked against the calendar date.
    pub weekday: Weekday,
    /// Day of the month, 1 to 31 (checked against the month and year).
    pub day: u8,
    /// Month, 1 (January) to 12 (December).
    pub month: u8,
    /// Four-digit year.
    pub year: u16,
    /// Hour, 0 to 23.
    pub hour: u8,
    /// Minute, 0 to 59.
    pub minute: u8,
    /// Second, 0 to 59.
    pub second: u8,
}

/// One non-blank line of a `.ipr` file: its position and its date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IprRecord {
    /// 1-based line number in the file.
    pub line: usize,
    /// The date on that line.
    pub date: HttpDate,
}

/// A parsed `.ipr` file: its dates in file order. An empty file has no records.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IprFile {
    /// Every date record, in file order.
    pub records: Vec<IprRecord>,
}

/// Why a byte sequence is not a readable `.ipr` file.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum IprError {
    /// The bytes are not the UTF-8 text the format uses: a UTF-16 byte order mark, a NUL byte,
    /// or bytes that are not valid UTF-8. The 10 installed files are all ASCII.
    #[error("not text in the expected encoding: {reason}")]
    Encoding {
        /// What was found.
        reason: &'static str,
    },
    /// A non-blank line is not a valid HTTP-date. A file cut off inside a date line has this
    /// shape; a file cut off at a line boundary parses, because the format has no end marker.
    #[error("line {line}: not a valid HTTP-date: {reason}")]
    MalformedDate {
        /// 1-based line number.
        line: usize,
        /// What is wrong with the line.
        reason: &'static str,
    },
}

/// Parses the bytes of one `.ipr` file.
///
/// Line ends may be CRLF or LF. A leading UTF-8 byte order mark is skipped. Blank lines (and
/// whitespace-only files, such as the empty installed files) yield no records and no error.
/// Each other line must be exactly one HTTP-date: `Wdy, DD Mon YYYY HH:MM:SS GMT`, with the
/// weekday matching the calendar date.
///
/// # Errors
/// [`IprError::Encoding`] for UTF-16 marks, NUL bytes or invalid UTF-8;
/// [`IprError::MalformedDate`] for a line that is not a valid date.
pub fn parse(bytes: &[u8]) -> Result<IprFile, IprError> {
    if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        return Err(IprError::Encoding {
            reason: "UTF-16 byte order mark",
        });
    }
    if bytes.contains(&0) {
        return Err(IprError::Encoding { reason: "NUL byte" });
    }
    let body = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let text = std::str::from_utf8(body).map_err(|_| IprError::Encoding {
        reason: "not valid UTF-8",
    })?;

    let mut records = Vec::new();
    for (index, raw) in text.split('\n').enumerate() {
        let line = index + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let date =
            parse_http_date(trimmed).map_err(|reason| IprError::MalformedDate { line, reason })?;
        records.push(IprRecord { line, date });
    }
    Ok(IprFile { records })
}
