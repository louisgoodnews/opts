//! Recovery after a save that did not finish: the leftover temporary file is removed, a damaged
//! target is restored from its backup, and the save is marked `recovered` in the journal.

use std::path::Path;

use opts_model::NativeTile;

use crate::io::{temp_path, write_atomic, StdFs};

use super::error::{file_err, ProjectError};
use super::journal::{append, read, unfinished, JournalEntry};
use super::Project;

/// What recovery did for one unfinished save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recovered {
    /// The sequence number of the save.
    pub seq: u64,
    /// The tile that the save was writing.
    pub name: String,
    /// A leftover `<name>.toml.tmp` was removed.
    pub temp_removed: bool,
    /// The target was damaged and was restored from its backup.
    pub restored_from_backup: bool,
}

/// The result of recovery: one entry per unfinished save, in journal order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecoveryReport {
    /// The saves that were handled.
    pub recovered: Vec<Recovered>,
}

/// Removes `path` if it exists. Returns whether a file was removed.
fn remove_if_exists(path: &Path) -> Result<bool, ProjectError> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(file_err(path, e)),
    }
}

/// Whether the file at `path` is a valid native tile.
fn is_valid_tile(path: &Path) -> bool {
    std::fs::read_to_string(path)
        .ok()
        .is_some_and(|text| NativeTile::from_toml(&text).is_ok())
}

/// Recovers every save of the project's journal that has no `commit` or `recovered`.
///
/// # Errors
/// The journal or a file cannot be read or written, or a damaged tile has no backup.
pub fn recover(project: &Project) -> Result<RecoveryReport, ProjectError> {
    let root = project.root();
    let mut report = RecoveryReport::default();
    for entry in unfinished(&read(root)?) {
        let JournalEntry::Begin { seq, name, backup } = entry else {
            continue;
        };
        let target = project.tile_path(&name)?;
        let temp = temp_path(&target).map_err(|e| file_err(&target, e))?;
        let temp_removed = remove_if_exists(&temp)?;
        let mut restored_from_backup = false;
        if !is_valid_tile(&target) {
            match backup {
                Some(rel) => {
                    let from = root.join(&rel);
                    let bytes = std::fs::read(&from).map_err(|e| file_err(&from, e))?;
                    write_atomic(&StdFs, &target, &bytes).map_err(crate::io::IoError::from)?;
                    restored_from_backup = true;
                }
                // The first save of this tile never completed: there is no previous version.
                None if !target.exists() => {}
                None => return Err(ProjectError::Unrecoverable(name)),
            }
        }
        append(root, &JournalEntry::Recovered { seq })?;
        report.recovered.push(Recovered {
            seq,
            name,
            temp_removed,
            restored_from_backup,
        });
    }
    Ok(report)
}
