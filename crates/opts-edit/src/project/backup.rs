//! Backups of the previous version of a tile: `.opts-editor/backups/<stamp>-<seq>/<name>.toml`.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use super::error::{file_err, ProjectError};
use super::save::write_synced;
use super::EDITOR_DIR;

/// Copies the current file at `target` into the backups folder, synced, and returns its path
/// relative to the project root. `None` when there is no previous version.
pub(crate) fn backup_previous(
    root: &Path,
    name: &str,
    target: &Path,
    seq: u64,
) -> Result<Option<String>, ProjectError> {
    let bytes = match std::fs::read(target) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(file_err(target, e)),
    };
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let rel = format!("{EDITOR_DIR}/backups/{millis:013}-{seq:06}/{name}.toml");
    let path = root.join(&rel);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| file_err(dir, e))?;
    }
    write_synced(&path, &bytes)?;
    Ok(Some(rel))
}
