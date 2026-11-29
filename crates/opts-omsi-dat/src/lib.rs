//! # OPTS OMSI `.dat` files (`opts-omsi-dat`)
//!
//! Reader for the star catalogue (`helper/stars.dat`), the one `.dat` file that is OMSI's own.
//! The format is a plain text table: one star per line, four tab-separated columns, CRLF or LF
//! line ends, ASCII only. Spec: `docs/src/formats/dat.md`.
//!
//! The other `.dat` files in the installation (a Java runtime binary, a zip archive, a Qt resource
//! and an installer stub) share no structure with the star table. They are not read here; passing
//! them to [`parse_star_table`] returns a typed [`DatError`] (`NotText` for the binary ones).
//!
//! What the reader establishes from the structure only: the column count, the numeric shape of
//! the first three columns, and the one-letter class of the fourth. What the columns *mean* is not
//! decided here; the spec page marks that ❓.
//!
//! Synthetic fixtures only (ADR-0002): the tests build their input in code. Error values carry
//! line and column numbers, never file content.

#![warn(missing_docs)]
#![deny(unsafe_code)]

use thiserror::Error;

/// The file extension this crate is for, without the dot.
pub const EXTENSION: &str = "dat";

/// One row of the star table.
///
/// The meanings of the fields are not confirmed (spec `docs/src/formats/dat.md`, Q-01 and Q-02).
#[derive(Debug, Clone, PartialEq)]
pub struct Star {
    /// Column 1. Read as right ascension in degrees ❓.
    pub ra: f64,
    /// Column 2. Read as declination in degrees ❓.
    pub dec: f64,
    /// Column 3. Read as a brightness value ❓ (Q-01); the scale is unknown.
    pub brightness: f64,
    /// Column 4. Read as a spectral class letter ❓. Observed: A B C F G K M N O S W.
    pub class: char,
}

/// A parsed star table: its rows in file order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StarTable {
    /// Every row, in file order.
    pub stars: Vec<Star>,
}

/// Why a `.dat` file is not a readable star table.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum DatError {
    /// A byte outside printable ASCII, tab, CR or LF. Binary files and UTF-16 files fail here.
    #[error("not ASCII text: byte {byte:#04x} at offset {offset}")]
    NotText {
        /// Byte offset of the first offending byte.
        offset: usize,
        /// The offending byte.
        byte: u8,
    },
    /// The file has no rows.
    #[error("no star rows in the file")]
    Empty,
    /// A row does not have exactly four tab-separated columns. A truncated last row is reported
    /// here.
    #[error("line {line}: expected 4 columns, found {found}")]
    ColumnCount {
        /// 1-based line number.
        line: usize,
        /// The number of columns found.
        found: usize,
    },
    /// A numeric column is not a plain decimal number (optional minus, digits, optional point).
    #[error("line {line}, column {column}: not a plain decimal number")]
    BadNumber {
        /// 1-based line number.
        line: usize,
        /// 1-based column number (1 to 3).
        column: usize,
    },
    /// The class column is not exactly one uppercase ASCII letter.
    #[error("line {line}: class column is not one uppercase letter")]
    BadClass {
        /// 1-based line number.
        line: usize,
    },
}

/// Parse a star table from the raw bytes of a `.dat` file.
///
/// Accepts CRLF and LF line ends, and a final row without a line end. Rejects anything that is
/// not ASCII text, a row with a column count other than four, a numeric column that is not a
/// plain decimal, and a class column that is not one uppercase letter. Never panics.
///
/// # Errors
///
/// Returns the first [`DatError`] found, scanning from the start of the file.
pub fn parse_star_table(bytes: &[u8]) -> Result<StarTable, DatError> {
    if let Some((offset, &byte)) = bytes
        .iter()
        .enumerate()
        .find(|(_, &b)| !(b == b'\t' || b == b'\r' || b == b'\n' || (0x20..0x7f).contains(&b)))
    {
        return Err(DatError::NotText { offset, byte });
    }

    let mut rows: Vec<&[u8]> = bytes.split(|&b| b == b'\n').collect();
    if rows.last().is_some_and(|last| last.is_empty()) {
        rows.pop();
    }
    let mut stars = Vec::new();
    for (index, raw) in rows.into_iter().enumerate() {
        let line = index + 1;
        let row = raw.strip_suffix(b"\r").unwrap_or(raw);
        let fields: Vec<&[u8]> = row.split(|&b| b == b'\t').collect();
        if fields.len() != 4 {
            return Err(DatError::ColumnCount {
                line,
                found: fields.len(),
            });
        }
        let ra = plain_decimal(fields[0], line, 1)?;
        let dec = plain_decimal(fields[1], line, 2)?;
        let brightness = plain_decimal(fields[2], line, 3)?;
        let class = match fields[3] {
            [c] if c.is_ascii_uppercase() => char::from(*c),
            _ => return Err(DatError::BadClass { line }),
        };
        stars.push(Star {
            ra,
            dec,
            brightness,
            class,
        });
    }

    if stars.is_empty() {
        return Err(DatError::Empty);
    }
    Ok(StarTable { stars })
}

/// Parse one numeric column: an optional `-`, digits, and at most one `.`. Rejects `+`,
/// exponents, `NaN`, `inf` and a lone sign or point.
fn plain_decimal(field: &[u8], line: usize, column: usize) -> Result<f64, DatError> {
    let bad = DatError::BadNumber { line, column };
    let body = field.strip_prefix(b"-").unwrap_or(field);
    let digits = body.iter().filter(|b| b.is_ascii_digit()).count();
    let points = body.iter().filter(|&&b| b == b'.').count();
    let only_numeric = body.iter().all(|b| b.is_ascii_digit() || *b == b'.');
    if digits == 0 || points > 1 || !only_numeric {
        return Err(bad);
    }
    // The bytes are now known to be ASCII digits, at most one point and an optional minus, so
    // the parse cannot fail; the error path is kept rather than unwrapped.
    std::str::from_utf8(field)
        .ok()
        .and_then(|s| s.parse::<f64>().ok())
        .ok_or(bad)
}
