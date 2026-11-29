//! # OPTS OMSI `.off` files (`opts-omsi-off`)
//!
//! Reader for the disabled texture-change lists (`.off`, 7 files in the 2026-11-29 installation:
//! 5 `werbungen_originale.off` and 2 `testanstrich.cti.off`). The format is a keyword-block text
//! file: free text (a banner and notes) before the first `[item]` keyword, then one `[item]`
//! block per texture change. Each block is exactly three parameter lines: the item name, the
//! `[CTCTexture]` name and the texture file name. The block scan and the text decoding come from
//! `opts-omsi-scan`; the shape is recorded in `docs/src/formats/off.md`.
//!
//! What the reader establishes from the structure only: the item blocks in file order and their
//! three fields as written (trimmed by the scanner). What the fields *mean* in OMSI is not decided
//! here; the spec page marks that ❓.
//!
//! Synthetic fixtures only (ADR-0002): the tests build their input in code.

#![warn(missing_docs)]
#![deny(unsafe_code)]

use opts_omsi_scan::{decode_bytes, scan_blocks_with};
use thiserror::Error;

/// The file extension this crate is for, without the dot.
pub const EXTENSION: &str = "off";

/// Number of parameter lines that follow each `[item]` keyword.
pub const ITEM_FIELDS: usize = 3;

/// One `[item]` block: a texture change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OffItem {
    /// 1-based line number of the `[item]` keyword line.
    pub line: usize,
    /// The first parameter line: the item name.
    pub name: String,
    /// The second parameter line: the `[CTCTexture]` name the item belongs to.
    pub texture_class: String,
    /// The third parameter line: the texture file name.
    pub texture_file: String,
}

/// A parsed `.off` file: its item blocks in file order. Free text before the first item is
/// not kept.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OffFile {
    /// Every `[item]` block, in file order.
    pub items: Vec<OffItem>,
}

/// Why a byte sequence is not a readable `.off` file.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum OffError {
    /// The input holds no bytes but whitespace.
    #[error("the file is empty")]
    Empty,
    /// The bytes are not the single-byte or UTF-8 text the format uses: a UTF-16 byte order mark
    /// or a NUL byte (binary, or UTF-16 without a mark).
    #[error("not text in the expected encoding: {reason}")]
    Encoding {
        /// What was found.
        reason: &'static str,
    },
    /// The text holds no `[item]` block at all.
    #[error("the file has no item block")]
    NoItem,
    /// An `[item]` block has fewer than three parameter lines. A file cut off inside a block
    /// has this shape.
    #[error("line {line}: the item block has {found} of 3 field lines")]
    TruncatedItem {
        /// 1-based line number of the `[item]` line.
        line: usize,
        /// How many parameter lines were found.
        found: usize,
    },
    /// One of the three parameter lines of an item is empty.
    #[error("line {line}: a field of the item block is empty")]
    EmptyField {
        /// 1-based line number of the `[item]` line.
        line: usize,
    },
}

/// Parses the bytes of one `.off` file.
///
/// Encoding is detected as in `opts-omsi-scan` (UTF-8, else CP1252), but a UTF-16 mark or a NUL
/// byte is an [`OffError::Encoding`]. A keyword must start in column 0: an indented `[item]`
/// block is an example, not an item (the same rule as `.oop` comments). Lines before the first
/// active `[item]` are ignored. Each item
/// takes the next three parameter lines; free text between items is dropped. The format has no
/// end marker, so a file cut off at a block boundary parses; a block cut short is an error.
///
/// # Errors
/// See [`OffError`].
pub fn parse(bytes: &[u8]) -> Result<OffFile, OffError> {
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Err(OffError::Empty);
    }
    if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        return Err(OffError::Encoding {
            reason: "UTF-16 byte order mark",
        });
    }
    if bytes.contains(&0) {
        return Err(OffError::Encoding { reason: "NUL byte" });
    }
    let text = decode_bytes(bytes);

    let blocks = scan_blocks_with(&text, |kw| (kw == "item").then_some(ITEM_FIELDS));
    if blocks.is_empty() {
        return Err(OffError::NoItem);
    }

    let mut items = Vec::with_capacity(blocks.len());
    for block in blocks {
        let line = block.line_number;
        let found = block.parameters.len();
        if found < ITEM_FIELDS {
            return Err(OffError::TruncatedItem { line, found });
        }
        if block.parameters.iter().any(String::is_empty) {
            return Err(OffError::EmptyField { line });
        }
        let mut fields = block.parameters.into_iter();
        items.push(OffItem {
            line,
            name: fields.next().unwrap_or_default(),
            texture_class: fields.next().unwrap_or_default(),
            texture_file: fields.next().unwrap_or_default(),
        });
    }
    Ok(OffFile { items })
}
