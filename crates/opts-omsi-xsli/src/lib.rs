//! # OPTS OMSI `.xsli` files (`opts-omsi-xsli`)
//!
//! Reader for the spline project files (`.xsli`, 5 in the 2026-11-27 installation). The files
//! are XML documents, not keyword-block text: the root is `SplineProject`, the bytes are UTF-8
//! with CRLF line ends, and no BOM. They are not a variant of the `.sli` keyword format
//! (`docs/src/formats/text/sli.md`), so the `.sli` reader and `opts-omsi-scan` are not used.
//!
//! The reader parses the document with a small strict XML reader (`xml.rs`, no dependency) into
//! a typed [`SplineProject`]. What the fields *mean* to the game is not decided here: OMSI is not
//! known to read these files, so the spec page `docs/src/formats/xsli.md` marks that ❓.
//!
//! Synthetic fixtures only (ADR-0002): the tests build their input in code.

#![warn(missing_docs)]
#![deny(unsafe_code)]

mod map;
mod project;
mod xml;

use thiserror::Error;
use xml::XmlError;

pub use project::{HeightProfile, SplineProject, Texture, TextureWrap};

/// The file extension this crate is for, without the dot.
pub const EXTENSION: &str = "xsli";

/// Why a byte sequence is not a readable `.xsli` file.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum XsliError {
    /// The bytes are not UTF-8 text: a UTF-16 byte order mark, a NUL byte, or invalid UTF-8
    /// (for example single-byte Windows-1252 text).
    #[error("not text in the expected encoding: {reason}")]
    Encoding {
        /// What was found.
        reason: &'static str,
    },
    /// The input ends before the document is complete (a file cut off, or empty).
    #[error("the document ends before it is complete")]
    UnexpectedEnd,
    /// The markup breaks the XML grammar at this byte offset.
    #[error("malformed markup at byte {offset}: {reason}")]
    Malformed {
        /// Byte offset of the problem in the decoded text.
        offset: usize,
        /// What is wrong.
        reason: &'static str,
    },
    /// A construct outside the supported XML subset (comments, CDATA, DOCTYPE, other entities).
    #[error("unsupported construct at byte {offset}: {what}")]
    Unsupported {
        /// Byte offset of the construct in the decoded text.
        offset: usize,
        /// The construct.
        what: &'static str,
    },
    /// The root element is not `SplineProject`.
    #[error("the root element is `{found}`, expected `SplineProject`")]
    WrongRoot {
        /// The root element name as found.
        found: String,
    },
    /// A required child element is missing.
    #[error("`{parent}` has no `{element}` element")]
    MissingElement {
        /// The parent element name.
        parent: String,
        /// The missing child element name.
        element: &'static str,
    },
    /// A child element is present but its text does not have the expected shape.
    #[error("`{element}` in `{parent}`: {reason}")]
    BadValue {
        /// The parent element name.
        parent: String,
        /// The element name.
        element: &'static str,
        /// What is wrong with the text (the text itself is not reported).
        reason: &'static str,
    },
}

impl From<XmlError> for XsliError {
    fn from(err: XmlError) -> Self {
        match err {
            XmlError::UnexpectedEnd => Self::UnexpectedEnd,
            XmlError::Malformed { offset, reason } => Self::Malformed { offset, reason },
            XmlError::Unsupported { offset, what } => Self::Unsupported { offset, what },
        }
    }
}

/// Parses an `.xsli` file from its bytes.
///
/// # Errors
///
/// Returns [`XsliError::Encoding`] for bytes that are not UTF-8, [`XsliError::UnexpectedEnd`]
/// for a truncated document, [`XsliError::Malformed`] and [`XsliError::Unsupported`] for
/// markup problems, and the `WrongRoot`, `MissingElement` and `BadValue` errors for documents
/// that are well-formed XML but not a readable spline project. Unknown child elements are
/// ignored. Never panics on any input.
pub fn parse(bytes: &[u8]) -> Result<SplineProject, XsliError> {
    if matches!(bytes, [0xFF, 0xFE, ..] | [0xFE, 0xFF, ..]) {
        return Err(XsliError::Encoding {
            reason: "UTF-16 byte order mark",
        });
    }
    if bytes.contains(&0) {
        return Err(XsliError::Encoding {
            reason: "NUL byte (binary or UTF-16 without a mark)",
        });
    }
    let text = std::str::from_utf8(bytes).map_err(|_| XsliError::Encoding {
        reason: "not UTF-8",
    })?;
    let root = xml::parse_document(text)?;
    map::project_from_root(&root)
}
