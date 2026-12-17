//! The atomic write: a temporary file next to the target, synced, then renamed over it.
//! A failure before the rename leaves the target as it was; the temporary file is removed.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// The steps of an atomic save, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveStep {
    /// Writing the temporary file.
    Write,
    /// Syncing the temporary file to disk.
    Sync,
    /// Renaming the temporary file over the target.
    Rename,
    /// Syncing the directory, so the rename survives a crash.
    SyncDir,
}

/// An atomic save failed at one step.
#[derive(Debug, thiserror::Error)]
#[error("save failed at {step:?} for {path}: {source}")]
pub struct SaveFailure {
    /// The step that failed.
    pub step: SaveStep,
    /// The target file of the save.
    pub path: PathBuf,
    /// The underlying error.
    pub source: io::Error,
}

/// The file operations of an atomic save. [`StdFs`] is the real one; tests wrap it to inject faults.
pub trait AtomicFs {
    /// Creates or truncates `path` and writes `bytes` to it.
    ///
    /// # Errors
    /// The file cannot be written.
    fn write_file(&self, path: &Path, bytes: &[u8]) -> io::Result<()>;
    /// Syncs the contents of `path` to disk.
    ///
    /// # Errors
    /// The sync fails.
    fn sync_file(&self, path: &Path) -> io::Result<()>;
    /// Renames `from` to `to`, replacing `to`.
    ///
    /// # Errors
    /// The rename fails.
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    /// Syncs the directory `dir` to disk.
    ///
    /// # Errors
    /// The sync fails.
    fn sync_dir(&self, dir: &Path) -> io::Result<()>;
    /// Removes `path`.
    ///
    /// # Errors
    /// The removal fails.
    fn remove_file(&self, path: &Path) -> io::Result<()>;
}

/// The standard file system.
#[derive(Debug, Clone, Copy, Default)]
pub struct StdFs;

impl AtomicFs for StdFs {
    fn write_file(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let mut file = File::create(path)?;
        file.write_all(bytes)
    }

    fn sync_file(&self, path: &Path) -> io::Result<()> {
        // Windows flushes buffers only through a handle with write access: a read-only
        // handle fails with "Access is denied" (os error 5). Unix accepts either.
        fs::OpenOptions::new().write(true).open(path)?.sync_all()
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        fs::rename(from, to)
    }

    #[cfg(not(windows))]
    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        File::open(dir)?.sync_all()
    }

    /// Windows cannot open a directory as a file, and NTFS has no directory flush; the rename
    /// is journaled by the file system, so there is nothing to sync here.
    #[cfg(windows)]
    fn sync_dir(&self, _dir: &Path) -> io::Result<()> {
        Ok(())
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        fs::remove_file(path)
    }
}

/// The temporary path of `path`: the same folder, the same name with `.tmp` appended.
pub(crate) fn temp_path(path: &Path) -> io::Result<PathBuf> {
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "the path has no file name"))?;
    let mut temp = name.to_os_string();
    temp.push(".tmp");
    Ok(path.with_file_name(temp))
}

fn failure(step: SaveStep, path: &Path, source: io::Error) -> SaveFailure {
    SaveFailure {
        step,
        path: path.to_path_buf(),
        source,
    }
}

/// Writes `bytes` to `path` atomically: temporary file, sync, rename, directory sync.
///
/// # Errors
/// A step failed. Before the rename, `path` is left as it was and the temporary file is removed
/// (best effort). After the rename, a failure at [`SaveStep::SyncDir`] means the new contents are
/// in place but may not survive a crash.
pub fn write_atomic<F: AtomicFs>(fs: &F, path: &Path, bytes: &[u8]) -> Result<(), SaveFailure> {
    let temp = temp_path(path).map_err(|e| failure(SaveStep::Write, path, e))?;
    let cleanup = |fs: &F| {
        // A leftover temporary file is harmless: the next save overwrites it.
        let _ = fs.remove_file(&temp);
    };
    if let Err(e) = fs.write_file(&temp, bytes) {
        cleanup(fs);
        return Err(failure(SaveStep::Write, path, e));
    }
    if let Err(e) = fs.sync_file(&temp) {
        cleanup(fs);
        return Err(failure(SaveStep::Sync, path, e));
    }
    if let Err(e) = fs.rename(&temp, path) {
        cleanup(fs);
        return Err(failure(SaveStep::Rename, path, e));
    }
    let dir = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    fs.sync_dir(dir)
        .map_err(|e| failure(SaveStep::SyncDir, path, e))
}
