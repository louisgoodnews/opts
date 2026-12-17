//! The errors of the project layer.

use std::path::PathBuf;

use opts_model::ManifestError;

use crate::io::IoError;

/// A project could not be created, opened, saved or recovered.
#[derive(Debug, thiserror::Error)]
pub enum ProjectError {
    /// A file or folder of the project could not be read or written.
    #[error("project file {path}: {source}")]
    File {
        /// The path that failed.
        path: PathBuf,
        /// The underlying error.
        source: std::io::Error,
    },
    /// The project manifest is not valid.
    #[error(transparent)]
    Manifest(#[from] ManifestError),
    /// A tile could not be read or saved.
    #[error(transparent)]
    Tile(#[from] IoError),
    /// The tile name is not a plain file name (letters, digits, `-` and `_`, 1 to 64 characters).
    #[error("tile name {0:?} is not a plain file name")]
    BadName(String),
    /// The journal has a line the reader does not know; it is kept, not guessed at.
    #[error("journal line {line} is not valid: {text:?}")]
    Journal {
        /// The line number, from 1.
        line: usize,
        /// The line as it is in the file.
        text: String,
    },
    /// The tile is damaged and has no backup to restore from.
    #[error("tile {0} is damaged and has no backup")]
    Unrecoverable(String),
    /// The folder is not a project: it has no `project.opts.toml`.
    #[error("{0} is not an OPTS project (no project.opts.toml)")]
    NotAProject(PathBuf),
}

/// Wraps an I/O error with the path it concerns.
pub(crate) fn file_err(path: &std::path::Path, source: std::io::Error) -> ProjectError {
    ProjectError::File {
        path: path.to_path_buf(),
        source,
    }
}
