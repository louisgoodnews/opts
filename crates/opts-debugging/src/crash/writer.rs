//! File creation and diagnostic output helpers for crash reports.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_NAME_ATTEMPTS: u32 = 100;

/// Creates the first free report file name in `dir` and writes `text` into it.
pub(super) fn write_new_file(
    dir: &Path,
    unix_time: u64,
    pid: u32,
    text: &str,
) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    for attempt in 0..MAX_NAME_ATTEMPTS {
        let name = if attempt == 0 {
            format!("opts-crash-{unix_time}-{pid}.txt")
        } else {
            format!("opts-crash-{unix_time}-{pid}-{attempt}.txt")
        };
        let path = dir.join(name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                file.write_all(text.as_bytes())?;
                return Ok(path);
            }
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
            Err(err) => return Err(err),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "no free crash report file name",
    ))
}

/// Returns the current time in whole seconds since the UNIX epoch, or 0 if the clock is before it.
pub(super) fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// Prints one line to stderr; a failed write is ignored so the panic hook never panics.
pub(super) fn note(message: &str) {
    let _ = writeln!(io::stderr(), "opts-debugging: {message}");
}
