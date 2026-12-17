//! Native tile files on disk: the native load and the atomic save ([files and fidelity §4](../../../../docs/src/editor/files-and-fidelity.md)).

mod atomic;

use std::path::{Path, PathBuf};

use opts_model::{NativeTile, NativeTileError};

pub(crate) use atomic::temp_path;
pub use atomic::{write_atomic, AtomicFs, SaveFailure, SaveStep, StdFs};

/// A native tile file could not be read, validated or saved.
#[derive(Debug, thiserror::Error)]
pub enum IoError {
    /// The file could not be read.
    #[error("cannot read {path}: {source}")]
    Read {
        /// The file that was read.
        path: PathBuf,
        /// The underlying error.
        source: std::io::Error,
    },
    /// The file is not a valid native tile, or the tile cannot be written.
    #[error(transparent)]
    Format(#[from] NativeTileError),
    /// The save failed at one step; the target file was not replaced by a partial write.
    #[error(transparent)]
    Save(#[from] SaveFailure),
}

/// Loads a native tile from a file (the native load source).
///
/// # Errors
/// The file cannot be read, or it is not a valid native tile.
pub fn load_tile(path: &Path) -> Result<NativeTile, IoError> {
    let text = std::fs::read_to_string(path).map_err(|source| IoError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(NativeTile::from_toml(&text)?)
}

/// Saves a native tile atomically with the standard file system.
///
/// # Errors
/// The tile cannot be written as TOML, or a step of the atomic save fails.
pub fn save_tile(path: &Path, tile: &NativeTile) -> Result<(), IoError> {
    save_tile_with(&StdFs, path, tile)
}

/// Saves a native tile atomically through the given file system (tests inject faults here).
///
/// # Errors
/// As [`save_tile`].
pub fn save_tile_with<F: AtomicFs>(fs: &F, path: &Path, tile: &NativeTile) -> Result<(), IoError> {
    let text = tile.to_toml()?;
    write_atomic(fs, path, text.as_bytes())?;
    Ok(())
}
