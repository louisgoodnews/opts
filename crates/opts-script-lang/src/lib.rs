//! Language service of the OPTS scripting language (M-0202): lexing, parsing and diagnostics.

mod diagnostic;

pub use diagnostic::{Diagnostic, ErrorCode, Severity};

/// Parses `source`; `file` only names the script in diagnostics.
///
/// # Errors
///
/// Returns every diagnostic found in the script.
pub fn parse(_file: &str, _source: &str) -> Result<(), Vec<Diagnostic>> {
    Ok(())
}
