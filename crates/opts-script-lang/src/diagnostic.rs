//! Diagnostics: what is wrong, where, and under which error code.

use thiserror::Error;

/// The stable identifier of a kind of error. `L` codes come from the lexer, `P` codes from the
/// parser, `C` codes from the checker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    /// A character, or a string escape, the language does not know.
    UnexpectedCharacter,
    /// A string that is not closed on its line.
    UnterminatedString,
    /// A number that does not fit its type.
    InvalidNumber,
    /// A required token is missing.
    ExpectedToken,
    /// An expression is missing.
    ExpectedExpression,
    /// A construct that is not part of the current language slice.
    Unsupported,
    /// The left side of `=` is neither a name nor a field.
    InvalidAssignTarget,
    /// An expression used as a statement that is not a call.
    NoEffect,
    /// Two statements on one line.
    ExpectedNewLine,
    /// Nesting beyond the parser's limit.
    TooDeep,
    /// Two types that do not fit: a value, a condition or an operand of the wrong type.
    TypeMismatch,
    /// A name that no binding, handler or host item defines.
    UnknownName,
    /// A field or method that the value's host object does not have.
    UnknownMember,
    /// A host name that belongs to another script kind than the one being checked.
    NotOwned,
    /// A field of the script's own object that is not a declared output (read only).
    NotAnOutput,
    /// A call with the wrong number of arguments or an argument of the wrong type.
    ArgumentMismatch,
    /// A type name in a `let` that the language does not know.
    UnknownType,
    /// A name declared twice in one block, or a handler given twice.
    DuplicateName,
}

impl ErrorCode {
    /// The code as shown to the user, for example `P001`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::UnexpectedCharacter => "L001",
            Self::UnterminatedString => "L002",
            Self::InvalidNumber => "L003",
            Self::ExpectedToken => "P001",
            Self::ExpectedExpression => "P002",
            Self::Unsupported => "P003",
            Self::InvalidAssignTarget => "P004",
            Self::NoEffect => "P005",
            Self::ExpectedNewLine => "P006",
            Self::TooDeep => "P007",
            Self::TypeMismatch => "C001",
            Self::UnknownName => "C002",
            Self::UnknownMember => "C003",
            Self::NotOwned => "C004",
            Self::NotAnOutput => "C005",
            Self::ArgumentMismatch => "C006",
            Self::UnknownType => "C007",
            Self::DuplicateName => "C008",
        }
    }
}

impl std::fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// How serious a diagnostic is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// The script must not run.
    Error,
}

/// One problem in one script file.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{file}:{line}:{column}: {code}: {message}")]
pub struct Diagnostic {
    /// The file name the caller passed in.
    pub file: String,
    /// Line, counted from 1.
    pub line: u32,
    /// Column in characters, counted from 1.
    pub column: u32,
    /// How serious the problem is.
    pub severity: Severity,
    /// The kind of error.
    pub code: ErrorCode,
    /// A plain-English explanation.
    pub message: String,
}
