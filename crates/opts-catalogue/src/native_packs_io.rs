//! Filesystem helpers for [`crate::native_packs`].

use std::fs;
use std::path::{Path, PathBuf};

use opts_model::pack::VEHICLE_FILE;

use crate::native_packs::NativePackError;

pub(crate) fn collect_vehicle_manifests(
    dir: &Path,
    out: &mut Vec<PathBuf>,
) -> Result<(), NativePackError> {
    for entry in read_dir_sorted(dir)? {
        if entry.is_dir() {
            collect_vehicle_manifests(&entry, out)?;
        } else if entry.file_name().and_then(|n| n.to_str()) == Some(VEHICLE_FILE) {
            out.push(entry);
        }
    }
    Ok(())
}

pub(crate) fn read_dir_sorted(dir: &Path) -> Result<Vec<PathBuf>, NativePackError> {
    let mut paths = Vec::new();
    let rd = fs::read_dir(dir).map_err(|source| NativePackError::Io {
        path: dir.to_path_buf(),
        source,
    })?;
    for entry in rd {
        let entry = entry.map_err(|source| NativePackError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        paths.push(entry.path());
    }
    paths.sort();
    Ok(paths)
}

pub(crate) fn read_text(path: &Path) -> Result<String, NativePackError> {
    fs::read_to_string(path).map_err(|source| NativePackError::Io {
        path: path.to_path_buf(),
        source,
    })
}
