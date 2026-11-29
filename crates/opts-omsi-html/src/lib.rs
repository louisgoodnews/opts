//! # OPTS OMSI `.html` files (`opts-omsi-html`)
//!
//! Structural reader for the tutorial and documentation pages (1,317 files under `Tutorials/` and
//! `Addons/`, plus one readme; census in `docs/src/formats/html.md`). It reports the document
//! kind, whether a `<!DOCTYPE>` is present, the text of the first `<title>` element, and the
//! number of elements directly inside `<body>`. It checks that the tags nest and close.
//!
//! What is deliberately not parsed: the content of `<script>` and `<style>` (skipped as raw
//! text), comments and declarations (skipped), entities (`&amp;` and the like are kept as
//! written), attribute values (not returned), and implied end tags (every element must be closed
//! explicitly, as the installed files do).
//!
//! Synthetic fixtures only (ADR-0002): the tests build their input in code.

#![warn(missing_docs)]
#![deny(unsafe_code)]

mod bytes;
mod decode;
mod scan;
mod tags;

use std::fmt;

/// The file extension this crate is for, without the dot.
pub const EXTENSION: &str = "html";

/// The kind of document, from its first element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentKind {
    /// The first element is `<html>`: a complete page.
    Html,
    /// The first element is anything else: a fragment.
    Fragment,
}

/// The structure of one `.html` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HtmlDocument {
    /// Whether the first element is `<html>` or a fragment.
    pub kind: DocumentKind,
    /// Whether a `<!DOCTYPE …>` declaration appears in the file.
    pub doctype: bool,
    /// The text of the first `<title>` element, with runs of whitespace collapsed; `None` when
    /// the document has no `<title>`. Entities are not decoded.
    pub title: Option<String>,
    /// The number of elements whose parent is a `<body>` element. Zero when there is no body.
    pub body_children: usize,
}

/// The kind of structural fault found in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MalformedKind {
    /// An end tag with no open element to close.
    UnexpectedEndTag {
        /// The name of the end tag, lower case.
        found: String,
    },
    /// An end tag that does not close the innermost open element.
    MismatchedEndTag {
        /// The innermost open element, lower case.
        expected: String,
        /// The name of the end tag, lower case.
        found: String,
    },
    /// The file ends while this element is still open.
    UnclosedElement {
        /// The element name, lower case.
        name: String,
    },
    /// A tag, declaration or processing instruction has no closing `>` (a file cut off inside it).
    UnterminatedTag,
    /// A `<!--` comment has no `-->`.
    UnterminatedComment,
    /// A `<script>` or `<style>` element has no matching end tag.
    UnterminatedRawText {
        /// The element name, lower case.
        name: String,
    },
}

/// Why a byte sequence is not a readable `.html` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HtmlError {
    /// The input holds no bytes but whitespace.
    Empty,
    /// The bytes are not one of the encodings the format uses: UTF-8 (with or without a BOM) or
    /// UTF-16 with a byte order mark. A single-byte file (CP1252 or ISO-8859-1 accents) and a
    /// NUL byte without a mark are this error.
    Encoding {
        /// What was found.
        reason: &'static str,
    },
    /// The text holds no element at all.
    NoElement,
    /// The tags do not nest or close. `line` is the 1-based line of the fault.
    Malformed {
        /// 1-based line number.
        line: usize,
        /// What is wrong at that line.
        kind: MalformedKind,
    },
}

impl fmt::Display for HtmlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "the file is empty"),
            Self::Encoding { reason } => write!(f, "not text in the expected encoding: {reason}"),
            Self::NoElement => write!(f, "the file has no element"),
            Self::Malformed { line, kind } => write!(f, "line {line}: {kind:?}"),
        }
    }
}

impl std::error::Error for HtmlError {}

/// Parses the bytes of one `.html` file.
///
/// # Errors
/// See [`HtmlError`]. A truncated file is an error (its `<html>` is never closed); this function
/// does not panic on any input.
pub fn parse(bytes: &[u8]) -> Result<HtmlDocument, HtmlError> {
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Err(HtmlError::Empty);
    }
    let text = decode::decode(bytes)?;
    let mut scan = scan::Scanner::new(&text);
    scan.run()?;
    scan.finish()
}
