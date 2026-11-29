//! The errors of the `.amf` reader.

use thiserror::Error;

/// Why a byte sequence is not a readable `.amf` file.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AmfError {
    /// The input holds no bytes but whitespace.
    #[error("the file is empty")]
    Empty,
    /// The bytes are not the single-byte or UTF-8 text the format uses: a UTF-16 byte order mark
    /// or a NUL byte.
    #[error("not text in the expected encoding: {reason}")]
    Encoding {
        /// What was found.
        reason: &'static str,
    },
    /// A header line before the first keyword has no `=`. A file cut off in the header has this
    /// shape.
    #[error("line {line}: a header line has no `=`")]
    MalformedHeaderLine {
        /// 1-based line number.
        line: usize,
    },
    /// A required header key is absent.
    #[error("the header has no `{key}=` line")]
    MissingHeaderKey {
        /// The key (`ID`, `MAJOR`, `MINOR`, `REVISION` or `BETA`).
        key: &'static str,
    },
    /// A header key occurs twice.
    #[error("line {line}: the header key `{key}` occurs twice")]
    DuplicateHeaderKey {
        /// The key.
        key: &'static str,
        /// 1-based line number of the second occurrence.
        line: usize,
    },
    /// A header value does not have the shape of its key (a number, or `True`/`False`).
    #[error("line {line}: the value of `{key}` has the wrong shape")]
    BadHeaderValue {
        /// The key.
        key: &'static str,
        /// 1-based line number.
        line: usize,
    },
    /// A line starts with `[` but does not end with `]`. A file cut off inside a keyword line
    /// has this shape.
    #[error("line {line}: a keyword line does not end with `]`")]
    UnterminatedKeyword {
        /// 1-based line number.
        line: usize,
    },
    /// A bracketed name holds something other than ASCII letters, digits and `_`, or is empty.
    #[error("line {line}: the bracketed name is not a keyword")]
    BadKeyword {
        /// 1-based line number.
        line: usize,
    },
    /// A bracketed keyword the structure does not establish.
    #[error("line {line}: unknown keyword `[{keyword}]`")]
    UnknownKeyword {
        /// The keyword in lower case.
        keyword: String,
        /// 1-based line number.
        line: usize,
    },
    /// A `[requires]` or `[uninstall]` block has no end marker before the next keyword or the
    /// end of the file. A file cut off inside such a block has this shape.
    #[error("line {line}: `[{keyword}]` has no `[{keyword}_end]`")]
    UnclosedSection {
        /// `requires` or `uninstall`.
        keyword: &'static str,
        /// 1-based line number of the opening keyword.
        line: usize,
    },
    /// An end marker with no opening keyword before it.
    #[error("line {line}: an end marker has no opening keyword")]
    EndWithoutStart {
        /// 1-based line number.
        line: usize,
    },
    /// A keyword block occurs twice.
    #[error("line {line}: `[{keyword}]` occurs twice")]
    DuplicateSection {
        /// The keyword.
        keyword: &'static str,
        /// 1-based line number of the second occurrence.
        line: usize,
    },
    /// Text between an end marker and the next keyword. The structure has none.
    #[error("line {line}: text after the end marker of this block")]
    StrayText {
        /// 1-based line number of the end marker.
        line: usize,
    },
    /// The `[uninstall]` block is missing. Every installed file has one.
    #[error("the file has no `[uninstall]` block")]
    MissingUninstall,
}
