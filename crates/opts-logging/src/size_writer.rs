//! Size-based rolling log file writer (OPTS-152 story L).
//!
//! Writes to `<dir>/<file_name>` and rolls it to `<dir>/<file_name>.1`, `.2`, ...
//! whenever appending a write would exceed `max_bytes`.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// An append-only file writer that rotates once the active file exceeds `max_bytes`.
pub struct SizeRollingWriter {
    dir: PathBuf,
    file_name: String,
    max_bytes: u64,
    current_bytes: u64,
    next_index: u32,
    file: Option<File>,
}

impl SizeRollingWriter {
    /// Creates a new size-rolling writer inside `dir` for `file_name`.
    ///
    /// # Errors
    ///
    /// Returns an error when `dir` cannot be created or the active file cannot be opened.
    pub fn new(dir: &Path, file_name: impl Into<String>, max_bytes: u64) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        let file_name = file_name.into();
        let path = dir.join(&file_name);
        let file = OpenOptions::new().create(true).append(true).open(&path)?;
        let current_bytes = file.metadata().map_or(0, |m| m.len());
        let next_index = next_archive_index(dir, &file_name);
        Ok(Self {
            dir: dir.to_path_buf(),
            file_name,
            max_bytes: max_bytes.max(1),
            current_bytes,
            next_index,
            file: Some(file),
        })
    }

    fn rotate(&mut self) -> io::Result<()> {
        let active = self.dir.join(&self.file_name);
        // Drop the old handle before renaming.
        self.file = None;
        if active.exists() {
            let archive = self
                .dir
                .join(format!("{}.{}", self.file_name, self.next_index));
            fs::rename(&active, archive)?;
            self.next_index = self.next_index.saturating_add(1);
        }
        let file = OpenOptions::new().create(true).append(true).open(&active)?;
        self.current_bytes = 0;
        self.file = Some(file);
        Ok(())
    }
}

impl Write for SizeRollingWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.current_bytes > 0
            && self.current_bytes.saturating_add(buf.len() as u64) > self.max_bytes
        {
            self.rotate()?;
        }
        if self.file.is_none() {
            self.rotate()?;
        }
        let written = self.file.as_mut().expect("file open").write(buf)?;
        self.current_bytes = self.current_bytes.saturating_add(written as u64);
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        match &mut self.file {
            Some(file) => file.flush(),
            None => Ok(()),
        }
    }
}

fn next_archive_index(dir: &Path, file_name: &str) -> u32 {
    let prefix = format!("{file_name}.");
    let max_idx = fs::read_dir(dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter_map(|name| name.strip_prefix(&prefix)?.parse::<u32>().ok())
        .max()
        .unwrap_or(0);
    max_idx.saturating_add(1)
}
