//! The error type of the `.ocu` reader.

use thiserror::Error;

/// Why a byte sequence is not a readable `.ocu` file.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum OcuError {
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
    /// The text holds no keyword line at all.
    #[error("the file has no keyword line")]
    NoKeyword,
    /// A list keyword (`[number_tour]`, `[type_tour]`, `[types_prefered]`, `[onlytypes]`) is not
    /// followed by `[end]`. A file cut off inside a list has this shape.
    #[error("line {line}: the list `[{keyword}]` is not closed by `[end]`")]
    UnterminatedList {
        /// The list keyword.
        keyword: String,
        /// 1-based line number of the list keyword.
        line: usize,
    },
    /// A block's values do not have the shape its keyword needs.
    #[error("line {line}: `[{keyword}]`: {reason}")]
    BadValue {
        /// The keyword.
        keyword: String,
        /// 1-based line number of the keyword line.
        line: usize,
        /// What is wrong.
        reason: &'static str,
    },
}
