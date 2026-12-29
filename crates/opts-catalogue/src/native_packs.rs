//! Discovery and validation of drop-in native content packs (`D-P23-1`–`D-P23-3`).
//!
//! Walks immediate subdirectories of a packs root (for example `assets/packs/`), parses and
//! validates `pack.toml`, `vehicle.toml`, and `parts/*.toml`, and enforces that every vehicle's
//! `.vbl` behaviour script exists on disk.

use std::fs;
use std::path::{Path, PathBuf};

use opts_model::pack::{PackError, PackManifest, VehicleManifest, PACK_FILE, VEHICLE_FILE};
use opts_model::pack_validate::PartManifest;
use thiserror::Error;

/// Error produced while discovering or validating a native content pack.
#[derive(Debug, Error)]
pub enum NativePackError {
    /// Filesystem read error.
    #[error("failed to read '{path}': {source}")]
    Io {
        /// Path that failed to read.
        path: PathBuf,
        /// Underlying OS error.
        source: std::io::Error,
    },
    /// Manifest parse or validation error.
    #[error("invalid manifest '{path}': {source}")]
    Manifest {
        /// Manifest file path.
        path: PathBuf,
        /// Validation error.
        source: PackError,
    },
    /// Required `.vbl` behaviour script is missing on disk.
    #[error("missing required VBL script '{0}'")]
    MissingBehaviour(PathBuf),
}

/// Validated vehicle entry discovered inside a native content pack.
#[derive(Debug, Clone, PartialEq)]
pub struct NativeVehicleEntry {
    /// Parsed and validated vehicle manifest.
    pub manifest: VehicleManifest,
    /// Absolute or root-relative path to `vehicle.toml`.
    pub manifest_path: PathBuf,
    /// Resolved path to the required `.vbl` source file.
    pub behaviour_path: PathBuf,
    /// Validated part manifests referenced by `root_part` and `attachments`.
    pub parts: Vec<PartManifest>,
}

/// Validated native content pack discovered under a packs root.
#[derive(Debug, Clone, PartialEq)]
pub struct NativePackEntry {
    /// Parsed and validated `pack.toml`.
    pub pack: PackManifest,
    /// Root folder of the pack.
    pub root: PathBuf,
    /// Validated vehicles sorted by id.
    pub vehicles: Vec<NativeVehicleEntry>,
}

/// Discover and validate all native packs inside `packs_root`.
///
/// Returns an empty vector when `packs_root` does not exist yet (for example an empty fresh
/// checkout without local packs).
pub fn scan_native_packs(packs_root: &Path) -> Result<Vec<NativePackEntry>, NativePackError> {
    if !packs_root.exists() {
        return Ok(Vec::new());
    }
    let mut dirs = read_dir_sorted(packs_root)?;
    let mut packs = Vec::new();
    for dir in dirs.drain(..) {
        if !dir.is_dir() {
            continue;
        }
        let pack_file = dir.join(PACK_FILE);
        if !pack_file.is_file() {
            continue;
        }
        let text = read_text(&pack_file)?;
        let pack = PackManifest::from_toml(&text).map_err(|source| NativePackError::Manifest {
            path: pack_file.clone(),
            source,
        })?;
        let vehicles_root = dir.join(&pack.roots.vehicles);
        let mut vehicle_files = Vec::new();
        if vehicles_root.exists() {
            collect_vehicle_manifests(&vehicles_root, &mut vehicle_files)?;
        }
        vehicle_files.sort();
        let mut vehicles = Vec::with_capacity(vehicle_files.len());
        for vf in vehicle_files {
            vehicles.push(load_vehicle(&dir, &vf)?);
        }
        vehicles.sort_by(|a, b| a.manifest.id.cmp(&b.manifest.id));
        packs.push(NativePackEntry {
            pack,
            root: dir,
            vehicles,
        });
    }
    packs.sort_by(|a, b| a.pack.id.cmp(&b.pack.id));
    Ok(packs)
}

fn load_vehicle(pack_root: &Path, vf: &Path) -> Result<NativeVehicleEntry, NativePackError> {
    let text = read_text(vf)?;
    let manifest =
        VehicleManifest::from_toml(&text).map_err(|source| NativePackError::Manifest {
            path: vf.to_path_buf(),
            source,
        })?;
    let behaviour_path = pack_root.join(&manifest.behaviour.source);
    if !behaviour_path.is_file() {
        return Err(NativePackError::MissingBehaviour(behaviour_path));
    }
    let vehicle_dir = vf.parent().unwrap_or(pack_root);
    let mut parts = Vec::with_capacity(1 + manifest.attachments.len());
    parts.push(load_part(&vehicle_dir.join(&manifest.root_part))?);
    for att in &manifest.attachments {
        parts.push(load_part(&vehicle_dir.join(&att.part))?);
    }
    manifest
        .validate_parts(&parts)
        .map_err(|source| NativePackError::Manifest {
            path: vf.to_path_buf(),
            source,
        })?;
    Ok(NativeVehicleEntry {
        manifest,
        manifest_path: vf.to_path_buf(),
        behaviour_path,
        parts,
    })
}

fn load_part(path: &Path) -> Result<PartManifest, NativePackError> {
    let text = read_text(path)?;
    PartManifest::from_toml(&text).map_err(|source| NativePackError::Manifest {
        path: path.to_path_buf(),
        source,
    })
}

fn collect_vehicle_manifests(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), NativePackError> {
    for entry in read_dir_sorted(dir)? {
        if entry.is_dir() {
            collect_vehicle_manifests(&entry, out)?;
        } else if entry.file_name().and_then(|n| n.to_str()) == Some(VEHICLE_FILE) {
            out.push(entry);
        }
    }
    Ok(())
}

fn read_dir_sorted(dir: &Path) -> Result<Vec<PathBuf>, NativePackError> {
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

fn read_text(path: &Path) -> Result<String, NativePackError> {
    fs::read_to_string(path).map_err(|source| NativePackError::Io {
        path: path.to_path_buf(),
        source,
    })
}
