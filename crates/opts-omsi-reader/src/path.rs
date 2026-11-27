//! Install-relative path resolution.
//!
//! The rules shared by every consumer: `\` and `/` both separate components, surrounding
//! whitespace is trimmed, empty and `.` components are dropped, and `..` removes the component
//! before it. Nothing above the install root is reachable, because a `..` at the root has nothing to
//! remove. Matching against the filesystem ignores case.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The entries of one directory: lower-cased file name to the entry's path.
pub type Listing = Arc<HashMap<String, PathBuf>>;

/// Splits an install-relative path into its normalised components, keeping their case.
///
/// `..` is resolved here, lexically, so the result never leaves the root it is applied to.
#[must_use]
pub fn components(rel: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    for comp in rel.split(['\\', '/']) {
        match comp.trim() {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            comp => parts.push(comp.to_string()),
        }
    }
    parts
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
/// disk; a missing path gives `None`.
pub fn walk<F>(start: &Path, rel: &str, mut list: F) -> Option<PathBuf>
where
    F: FnMut(&Path) -> Option<Listing>,
{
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
/// `None` when no such file or directory exists below `root`.
#[must_use]
pub fn find_file(root: &Path, rel: &str) -> Option<PathBuf> {
    walk(root, rel, list_dir)
}
