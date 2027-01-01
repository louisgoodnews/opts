//! The optional local profile file. The caller chooses the folder; nothing here knows a path of
//! the user's system. The file is plain JSON the user can read and delete.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::profile::HardwareProfile;

/// File name inside the folder.
pub const FILE_NAME: &str = "hardware.json";

/// Full path of the profile file in `dir`.
#[must_use]
pub fn path(dir: &Path) -> PathBuf {
    dir.join(FILE_NAME)
}

/// Writes the profile (via a temporary file, so a crash never leaves half a file).
///
/// # Errors
/// I/O errors.
pub fn save(dir: &Path, profile: &HardwareProfile) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("{FILE_NAME}.tmp"));
    fs::write(&tmp, profile.to_json())?;
    fs::rename(&tmp, path(dir))
}

/// Reads the stored profile; `None` when absent or unreadable (an unreadable file is ignored,
/// the probe simply runs again).
#[must_use]
pub fn load(dir: &Path) -> Option<HardwareProfile> {
    let text = fs::read_to_string(path(dir)).ok()?;
    HardwareProfile::from_json(&text).ok()
}

/// Deletes the stored profile; `true` when a file was removed.
#[must_use]
pub fn delete(dir: &Path) -> bool {
    fs::remove_file(path(dir)).is_ok()
}

/// Keeps the benchmark results of `cached` when they were measured on the same hardware class as
/// `fresh`.
#[must_use]
pub fn with_cached_bench(
    mut fresh: HardwareProfile,
    cached: Option<&HardwareProfile>,
) -> HardwareProfile {
    if let Some(c) = cached {
        let class = fresh.class_hash();
        if c.bench
            .measured_for_class
            .known()
            .is_some_and(|h| *h == class)
        {
            fresh.bench = c.bench.clone();
        }
    }
    fresh
}

#[cfg(test)]
#[path = "store/tests/unit.rs"]
mod tests;
