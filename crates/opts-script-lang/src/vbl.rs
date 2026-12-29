//! VBL diagnostic interop mapping onto `opts-script-lang`'s [`ErrorCode`] (M-0204).
//!
//! Allows VBL front-end diagnostics (`Span(path, line, column)`) to flow directly into
//! `opts-script-canvas` using the same typed error codes as native scripts.

use crate::diagnostic::ErrorCode;

/// A VBL diagnostic with its source location preserved for editor squiggles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VblDiagnostic {
    /// Mapped native error code.
    pub code: ErrorCode,
    /// Human-readable message from the VBL checker.
    pub message: String,
    /// Source file path.
    pub path: String,
    /// 1-based line number.
    pub line: usize,
    /// 1-based column number.
    pub column: usize,
}

impl VblDiagnostic {
    /// Constructs a [`VblDiagnostic`] by mapping a VBL diagnostic `kind` tag to [`ErrorCode`].
    #[must_use]
    pub fn from_vbl(
        kind: &str,
        message: impl Into<String>,
        path: impl Into<String>,
        line: usize,
        column: usize,
    ) -> Self {
        Self {
            code: map_vbl_error_code(kind),
            message: message.into(),
            path: path.into(),
            line,
            column,
        }
    }
}

/// Maps a VBL diagnostic kind string onto the closest [`ErrorCode`] variant.
#[must_use]
pub fn map_vbl_error_code(kind: &str) -> ErrorCode {
    match kind {
        "unexpected_char" => ErrorCode::UnexpectedCharacter,
        "unterminated_string" => ErrorCode::UnterminatedString,
        "invalid_number" => ErrorCode::InvalidNumber,
        "expected_token" => ErrorCode::ExpectedToken,
        "expected_expr" => ErrorCode::ExpectedExpression,
        "expected_newline" => ErrorCode::ExpectedNewLine,
        "too_deep" => ErrorCode::TooDeep,
        "invalid_assign" => ErrorCode::InvalidAssignTarget,
        "no_effect" => ErrorCode::NoEffect,
        "unit_mismatch" | "type_mismatch" => ErrorCode::TypeMismatch,
        "unknown_name" => ErrorCode::UnknownName,
        "unknown_member" => ErrorCode::UnknownMember,
        "unknown_type" => ErrorCode::UnknownType,
        "not_owned" => ErrorCode::NotOwned,
        "not_an_output" => ErrorCode::NotAnOutput,
        "arg_mismatch" => ErrorCode::ArgumentMismatch,
        "duplicate_name" => ErrorCode::DuplicateName,
        _ => ErrorCode::Unsupported,
    }
}
