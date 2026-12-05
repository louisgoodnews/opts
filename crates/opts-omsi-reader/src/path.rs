//! Install-relative path resolution.
//!
//! The normalisation rules (separators, `.` and `..`, the escape check, the normalised form) live
//! in `opts-types` and are re-exported here. This module adds the filesystem side: `\` and `/` are
//! equivalent, and [`walk`] and [`find_file`] match names ignoring case. A `..` that would climb
//! above the root is an *escape*: it is never clamped to the root. [`walk`] and [`find_file`]
//! reject an escape (return `None`) and log it on the `opts_omsi_reader::escape` target, so no
//! file outside the install is ever read through one.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub use opts_types::path::{components, escapes, normalize, reject_escape};

/// The entries of one directory: lower-cased file name to the entry's path.
pub type Listing = Arc<HashMap<String, PathBuf>>;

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
