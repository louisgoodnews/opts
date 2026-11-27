//! Install-relative path resolution.
//!
//! The rules shared by every consumer: `\` and `/` both separate components, surrounding
//! whitespace is trimmed, empty and `.` components are dropped, and `..` removes the component
//! before it. A `..` that would climb above the root is an *escape*: it is never clamped to the
//! root. [`walk`] and [`find_file`] reject an escape (return `None`) and log it on the
//! `opts_omsi_reader::escape` target, so no file outside the install is ever read through one.
//! Matching against the filesystem ignores case.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The entries of one directory: lower-cased file name to the entry's path.
pub type Listing = Arc<HashMap<String, PathBuf>>;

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

/// Records a rejected escape on the `opts_omsi_reader::escape` target (level `warn`): the
/// reference as written and the directory it was resolved from. Logs the path only, never file
/// contents.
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

/// Reads the entries of `dir` for case-insensitive matching, or `None` when it cannot be read.
#[must_use]
pub fn list_dir(dir: &Path) -> Option<Listing> {
    let mut map = HashMap::new();
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        map.insert(
            entry.file_name().to_string_lossy().to_lowercase(),
            entry.path(),
        );
    }
    Some(Arc::new(map))
}

/// Walks the components of `rel` down from `start`, matching each name exactly when it exists and
/// otherwise case-insensitively through `list`.
///
/// `list` supplies the entries of a directory, so a caller can cache them. The result exists on
/// disk; a missing path gives `None`. A path that escapes `start` gives `None` and is logged
/// ([`reject_escape`]).
pub fn walk<F>(start: &Path, rel: &str, mut list: F) -> Option<PathBuf>
where
    F: FnMut(&Path) -> Option<Listing>,
{
    if escapes(rel) {
        reject_escape(rel, start);
        return None;
    }
    let mut cur = start.to_path_buf();
    for comp in components(rel) {
        let direct = cur.join(&comp);
        if direct.exists() {
            cur = direct;
            continue;
        }
        cur = list(&cur)?.get(&comp.to_lowercase())?.clone();
    }
    cur.exists().then_some(cur)
}

/// Resolves `rel` against `root` on the filesystem, ignoring case and accepting either separator.
///
/// `None` when no such file or directory exists below `root`, or when `rel` escapes `root`.
#[must_use]
pub fn find_file(root: &Path, rel: &str) -> Option<PathBuf> {
    walk(root, rel, list_dir)
}
