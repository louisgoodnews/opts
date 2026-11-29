//! # OPTS OMSI `.amf` files (`opts-omsi-amf`)
//!
//! Reader for the add-on manifests (43 files in the 2026-11-27 installation inventory). The
//! structure, established from the files by counts and key names only:
//!
//! * a header of `KEY=value` lines before any keyword: `ID`, `MAJOR`, `MINOR`, `REVISION` and
//!   `BETA` in every file;
//! * `[requires]` … `[requires_end]` (optional; 41 files), a list of plain lines;
//! * `[uninstall]` … `[uninstall_end]` (in every file), a list of backslash-led paths;
//! * `[feedback]` (11 files), free text with **no** end marker; it runs to the next keyword.
//!
//! Every file is CRLF, 40 are pure ASCII and 3 hold bytes that are CP1252. The keyword blocks
//! come from `opts-omsi-scan`, which also decodes the text. The header is read here, because
//! the scanner ignores lines before the first keyword.
//!
//! What the reader does not decide: what the header numbers mean beyond their shape, what the
//! `[requires]` lines name (❓), and whether a feedback line starting with `//` or `#` is text
//! (the scanner drops those). The spec page `docs/src/formats/text/misc-types.md` marks these.
//!
//! Synthetic fixtures only (ADR-0002): the tests build their input in code.

#![warn(missing_docs)]
#![deny(unsafe_code)]

mod error;
mod header;
mod sections;

use opts_omsi_scan::decode_bytes;

pub use error::AmfError;
pub use header::AmfHeader;

/// The file extension this crate is for, without the dot.
pub const EXTENSION: &str = "amf";

/// A parsed `.amf` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmfFile {
    /// The five header keys, typed by their shape.
    pub header: AmfHeader,
    /// Header lines with a key the reader does not type, kept as written (key, value).
    pub extra_header: Vec<(String, String)>,
    /// The `[requires]` lines, trimmed, in file order. Empty if the block is empty or absent.
    pub requires: Vec<String>,
    /// The `[uninstall]` lines, trimmed, in file order (backslash-led paths).
    pub uninstall: Vec<String>,
    /// The `[feedback]` lines, trimmed, or `None` if the block is absent.
    pub feedback: Option<Vec<String>>,
}

/// Parses the bytes of one `.amf` file.
///
/// Encoding is detected as in `opts-omsi-scan` (UTF-8 with a BOM stripped, else CP1252), but a
/// UTF-16 mark or a NUL byte is an [`AmfError::Encoding`]. Blank lines are skipped. Every
/// keyword must be one of the five the structure establishes, `[requires]` and `[uninstall]`
/// must be closed, and the header must come first and be complete.
///
/// # Errors
/// See [`AmfError`].
pub fn parse(bytes: &[u8]) -> Result<AmfFile, AmfError> {
    check_bytes(bytes)?;
    let text = decode_bytes(bytes);
    let lines: Vec<&str> = text.lines().collect();
    // The header is every line before the first line that starts with `[`.
    let first_keyword = lines
        .iter()
        .position(|line| line.starts_with('['))
        .unwrap_or(lines.len());
    let (header, extra_header) = header::read(&lines[..first_keyword])?;
    sections::check_keyword_lines(&lines[first_keyword..], first_keyword)?;
    let sections = sections::read(&lines[first_keyword..].join("\n"), first_keyword)?;
    Ok(AmfFile {
        header,
        extra_header,
        requires: sections.requires.unwrap_or_default(),
        uninstall: sections.uninstall.ok_or(AmfError::MissingUninstall)?,
        feedback: sections.feedback,
    })
}

/// Rejects input that is empty, or that is not the text the format uses.
fn check_bytes(bytes: &[u8]) -> Result<(), AmfError> {
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Err(AmfError::Empty);
    }
    if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        return Err(AmfError::Encoding {
            reason: "UTF-16 byte order mark",
        });
    }
    if bytes.contains(&0) {
        return Err(AmfError::Encoding { reason: "NUL byte" });
    }
    Ok(())
}
