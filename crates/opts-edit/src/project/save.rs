//! The journaled save: backup of the previous version, `begin`, the atomic write, `commit`.
//! A kill at any point leaves a state that [`super::recover`] completes or rolls back.

use std::fs::File;
use std::io::Write;
use std::path::Path;

use opts_model::NativeTile;

use crate::io::{write_atomic, AtomicFs, IoError, StdFs};

use super::backup::backup_previous;
use super::error::{file_err, ProjectError};
use super::journal::{append, next_seq, read, JournalEntry};
use super::Project;

/// Writes `bytes` to `path` and syncs them to disk.
pub(crate) fn write_synced(path: &Path, bytes: &[u8]) -> Result<(), ProjectError> {
    let mut file = File::create(path).map_err(|e| file_err(path, e))?;
    file.write_all(bytes).map_err(|e| file_err(path, e))?;
    file.sync_all().map_err(|e| file_err(path, e))
}

/// Saves a tile in the project with the standard file system; returns the save's sequence number.
///
/// # Errors
/// As [`save_tile_journaled_with`].
pub fn save_tile_journaled(
    project: &Project,
    name: &str,
    tile: &NativeTile,
) -> Result<u64, ProjectError> {
    save_tile_journaled_with(&StdFs, project, name, tile)
}

/// Saves a tile in the project through the given file system (tests inject faults here).
///
/// The tile is validated before anything is touched. A failure after `begin` leaves the journal
/// with an unfinished save; the next [`Project::open`] recovers it.
///
/// # Errors
/// The name is not valid, the tile cannot be written as TOML, the backup or the journal cannot
/// be written, or the atomic write fails.
pub fn save_tile_journaled_with<F: AtomicFs>(
    fs: &F,
    project: &Project,
    name: &str,
    tile: &NativeTile,
) -> Result<u64, ProjectError> {
    let target = project.tile_path(name)?;
    let text = tile.to_toml().map_err(IoError::from)?;
    let root = project.root();
    let seq = next_seq(&read(root)?);
    let backup = backup_previous(root, name, &target, seq)?;
    append(
        root,
        &JournalEntry::Begin {
            seq,
            name: name.to_string(),
            backup,
        },
    )?;
    write_atomic(fs, &target, text.as_bytes()).map_err(IoError::from)?;
    append(root, &JournalEntry::Commit { seq })?;
    Ok(seq)
}
