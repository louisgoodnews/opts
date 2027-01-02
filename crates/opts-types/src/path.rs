//! Install-relative path normalisation: separators, `.` and `..`, and the escape check.
//!
//! The rules shared by every consumer: `\` and `/` both separate components, surrounding
//! whitespace is trimmed, empty and `.` components are dropped, and `..` removes the component
//! before it. A `..` that would climb above the root is an *escape*: it is never clamped to the
//! root. Callers reject an escape (see [`escapes`]) and may log it with [`reject_escape`].
//!
//! Pure string handling: no filesystem access and no file format.

#[cfg(test)]
#[path = "path/tests/unit.rs"]
mod tests;

use std::path::Path;

/// Splits an install-relative path into its normalised components, keeping their case.
///
/// `..` is resolved lexically. A `..` with nothing before it to remove is kept as a `..`
/// component: that path escapes the root it is applied to (see [`escapes`]).
#[must_use]
pub fn components(rel: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    for comp in rel.split(['\\', '/']) {
        match comp.trim() {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|p| p != "..") {
                    parts.pop();
                } else {
                    parts.push("..".to_string());
                }
            }
            comp => parts.push(comp.to_string()),
        }
    }
    parts
}

/// Whether `rel` climbs above the root it is applied to, so that no lookup may resolve it.
#[must_use]
pub fn escapes(rel: &str) -> bool {
    components(rel).iter().any(|c| c == "..")
}

/// Records a rejected escape on the `opts_omsi_reader::escape` tracing target (level `warn`):
/// the reference as written and the directory it was resolved from. Logs the path only, never
/// file contents. The target keeps its name so that existing log filters still match.
pub fn reject_escape(reference: &str, from: &Path) {
    tracing::warn!(
        target: "opts_omsi_reader::escape",
        reference = %reference,
        from = %from.display(),
        "rejected an install path that climbs above the install root",
    );
}

/// The normalised form of an install-relative path: [`components`] joined with `/`.
#[must_use]
pub fn normalize(rel: &str) -> String {
    components(rel).join("/")
}
