//! Reading a resolved file into bytes, with the crate's one error type.

use crate::path::{escapes, reject_escape};
use std::path::{Path, PathBuf};

/// Why a file could not be read.
#[derive(Debug, thiserror::Error)]
pub enum ReadError {
    /// No file or directory matches the install-relative path.
    #[error("file not found under the install root: {0}")]
    NotFound(String),
    /// The path climbs above the install root with `..`; it is rejected, never clamped. Logged on
    /// the `opts_omsi_reader::escape` target.
    #[error("path climbs above the install root: {0}")]
    Escape(String),
    /// The path resolved, but the file could not be read.
    #[error("cannot read {path}: {source}")]
    Io {
        /// The file that failed.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },
}

/// Reads the whole file at `path` into bytes.
///
/// # Errors
/// [`ReadError::Io`] when the file cannot be read.
pub fn read_file(path: &Path) -> Result<Vec<u8>, ReadError> {
    std::fs::read(path).map_err(|source| ReadError::Io {
        path: path.to_path_buf(),
        source,
    })
}

/// Resolves the install-relative `rel` against `root` ([`crate::find_file`]) and reads the file.
///
/// # Errors
/// [`ReadError::Escape`] when `rel` climbs above `root` (nothing is read); [`ReadError::NotFound`]
/// when the path does not resolve; [`ReadError::Io`] when it resolves but cannot be read.
pub fn read_resolved(root: &Path, rel: &str) -> Result<Vec<u8>, ReadError> {
    if escapes(rel) {
        reject_escape(rel, root);
        return Err(ReadError::Escape(rel.to_string()));
    }
    let path = crate::find_file(root, rel).ok_or_else(|| ReadError::NotFound(rel.to_string()))?;
    read_file(&path)
}
