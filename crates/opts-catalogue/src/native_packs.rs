//! Discovery and validation of drop-in native content packs (`D-P23-1`–`D-P23-3`).
//!
//! Walks immediate subdirectories of a packs root (for example `assets/packs/`), parses and
//! validates `pack.toml`, `vehicle.toml`, and `parts/*.toml`, and enforces that every vehicle's
//! `.vbl` behaviour script exists on disk.

use std::path::{Path, PathBuf};

use opts_model::pack::{PackError, PackManifest, VehicleKind, VehicleManifest, PACK_FILE};
use opts_model::pack_validate::PartManifest;
use opts_vbl::{compile_vbl, CompiledVbl, VblError};
use thiserror::Error;

use crate::native_packs_io::{collect_vehicle_manifests, read_dir_sorted, read_text};
use crate::records::VehicleRecord;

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
        /// Validation error; boxed because every `Result` of this module carries its size.
        source: Box<PackError>,
    },
    /// Required `.vbl` behaviour script is missing on disk.
    #[error("missing required VBL script '{0}'")]
    MissingBehaviour(PathBuf),
    /// Failed to compile the vehicle's `.vbl` script.
    #[error("failed to compile VBL script '{path}': {source}")]
    Vbl {
        /// Path to the `.vbl` script.
        path: PathBuf,
        /// Underlying compiler error.
        source: VblError,
    },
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

impl NativeVehicleEntry {
    /// Convert this native pack vehicle into a menu [`VehicleRecord`].
    #[must_use]
    pub fn to_vehicle_record(&self, pack_maker: &str, entity_id: i64) -> VehicleRecord {
        let class = match self.manifest.kind {
            VehicleKind::Bus | VehicleKind::Trolleybus => "road",
            VehicleKind::Tram | VehicleKind::Rail => "rail",
        };
        VehicleRecord {
            entity_id,
            id: self.manifest.id.clone(),
            marker_file: self.manifest_path.to_string_lossy().into_owned(),
            manufacturer: pack_maker.to_owned(),
            model: self.manifest.badge.clone(),
            livery: self.manifest.default_repaint.clone(),
            description: format!("Native VBL vehicle ({})", self.manifest.behaviour.source),
            mass_tonnes: None,
            class: Some(class.to_owned()),
        }
    }

    /// Read and compile this vehicle's required `.vbl` script to bytecode and native acoustics.
    pub fn compile_behaviour(&self) -> Result<CompiledVbl, NativePackError> {
        let src = read_text(&self.behaviour_path)?;
        let label = self.behaviour_path.to_string_lossy();
        compile_vbl(&label, &src).map_err(|source| NativePackError::Vbl {
            path: self.behaviour_path.clone(),
            source,
        })
    }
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
/// Returns an empty vector when `packs_root` does not exist yet.
pub fn scan_native_packs(packs_root: &Path) -> Result<Vec<NativePackEntry>, NativePackError> {
    if !packs_root.exists() {
        return Ok(Vec::new());
    }
    let mut packs = Vec::new();
    for dir in read_dir_sorted(packs_root)? {
        let pack_file = dir.join(PACK_FILE);
        if !dir.is_dir() || !pack_file.is_file() {
            continue;
        }
        let text = read_text(&pack_file)?;
        let pack = PackManifest::from_toml(&text).map_err(|source| NativePackError::Manifest {
            path: pack_file.clone(),
            source: Box::new(source),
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
            source: Box::new(source),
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
            source: Box::new(source),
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
        source: Box::new(source),
    })
}

#[cfg(test)]
mod tests {
    use super::NativePackError;

    /// Clippy refuses error types of 128 bytes and more. A path takes 8 bytes more on Windows than
    /// on Linux, so the limit here is low enough to notice the growth on every system.
    #[test]
    fn the_error_stays_small_enough_for_windows() {
        let size = size_of::<NativePackError>();
        assert!(size <= 96, "NativePackError has {size} bytes");
    }
}
