//! # OPTS OMSI `.rra` files (`opts-omsi-rra`)
//!
//! Reader for the `.rra` files of the installation (74 in the 2026-11-29 census: 33 keyword-text
//! files, 37 bitmaps and 4 OLE2 compound files; see `docs/src/formats/text/misc-types.md`).
//!
//! The first bytes choose the family: `BM` is a bitmap ([`bitmap`]), the OLE2 signature is
//! reported as unsupported, and anything else must be UTF-8 keyword text ([`text`]). What the
//! fields mean is not decided here; the spec marks that ❓.
//!
//! Synthetic fixtures only (ADR-0002): the tests build their input in code.

#![warn(missing_docs)]
#![deny(unsafe_code)]

pub mod bitmap;
pub mod text;

use opts_omsi_binary::cursor::CursorError;
use thiserror::Error;

pub use bitmap::BitmapHeader;
pub use text::SurfaceFile;

/// The file extension this crate is for, without the dot.
pub const EXTENSION: &str = "rra";

/// One parsed `.rra` file, typed by its family.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RraFile {
    /// Keyword text with one `[surface]` block (33 installed files).
    Surface(SurfaceFile),
    /// A Windows bitmap header and its size check (37 installed files).
    Bitmap(BitmapHeader),
}

/// Why a byte sequence is not a readable `.rra` file.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RraError {
    /// The input holds no bytes but whitespace.
    #[error("the file is empty")]
    Empty,
    /// The bytes are neither a bitmap nor UTF-8 text: a UTF-16 mark, a NUL byte or a
    /// single-byte encoding such as CP1252.
    #[error("not text in the expected encoding: {reason}")]
    Encoding {
        /// What was found.
        reason: &'static str,
    },
    /// A family that is recognised but not read (OLE2 compound files; no structure established).
    #[error("unsupported `.rra` family: {reason}")]
    Unsupported {
        /// Why the family is not read.
        reason: &'static str,
    },
    /// A bitmap is shorter than its declared size, or a read ran past the end.
    #[error("bitmap truncated: {0}")]
    Truncated(#[from] CursorError),
    /// The bitmap's declared file size is not the length of the input.
    #[error("bitmap size field says {declared} bytes, the input has {actual}")]
    SizeMismatch {
        /// The size from the file header.
        declared: u32,
        /// The number of bytes given.
        actual: usize,
    },
    /// A bitmap header field has a value this reader does not read.
    #[error("bitmap header: {reason}")]
    Bitmap {
        /// What is unexpected.
        reason: &'static str,
    },
    /// A keyword-text file does not match the `[surface]` shape.
    #[error("line {line}: {reason}")]
    Text {
        /// 1-based line number.
        line: usize,
        /// What is wrong.
        reason: &'static str,
    },
    /// A keyword-text file ends before its `[surface]` value (a file cut at a line boundary).
    #[error("the file ends before the value of its [surface] block")]
    MissingValue,
}

/// Parses the bytes of one `.rra` file, choosing the family by its first bytes.
///
/// # Errors
/// See [`RraError`].
pub fn parse(bytes: &[u8]) -> Result<RraFile, RraError> {
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Err(RraError::Empty);
    }
    if bytes.starts_with(b"BM") {
        return bitmap::parse_bitmap(bytes).map(RraFile::Bitmap);
    }
    if bytes.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
        return Err(RraError::Unsupported {
            reason: "OLE2 compound file; no structure established",
        });
    }
    if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        return Err(RraError::Encoding {
            reason: "UTF-16 byte order mark",
        });
    }
    if bytes.contains(&0) {
        return Err(RraError::Encoding { reason: "NUL byte" });
    }
    text::parse_text(bytes).map(RraFile::Surface)
}
