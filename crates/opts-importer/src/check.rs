//! Hot reload checks: whether the bytes of one changed OMSI file parse as its kind. Each arm is
//! the importer bridge the loaders use, so a check and a load cannot disagree about a file (R3:
//! the parser decides; nothing is re-derived here).

use crate::ScanError;

/// The file kinds a hot reload checks before it replaces the loaded content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckKind {
    /// A scenery object (`.sco`).
    Sco,
    /// A map tile (`.map` tile file).
    Tile,
    /// A height grid (`.map.terrain`).
    Terrain,
    /// A spline profile (`.sli`).
    Sli,
    /// A bus or vehicle manifest (`.bus`).
    Bus,
    /// A human profile (`.hum`).
    Human,
    /// A vehicle model configuration (`model*.cfg`).
    ModelConfig,
    /// A map scenario manifest (`global.cfg`).
    MapManifest,
}

/// Parses `bytes` as `kind` through the importer bridge and returns the scan error on failure.
///
/// # Errors
/// The bytes are not a readable file of `kind`. The error carries the parser's message.
pub fn check_bytes(kind: CheckKind, bytes: &[u8]) -> Result<(), ScanError> {
    match kind {
        CheckKind::Sco => crate::scenery::scenery_from_bytes(bytes).map(|_| ()),
        CheckKind::Tile => crate::map_tile::map_tile_from_bytes(bytes).map(|_| ()),
        CheckKind::Terrain => crate::map_terrain::terrain_from_bytes(bytes).map(|_| ()),
        CheckKind::Sli => crate::spline::spline_from_bytes(bytes).map(|_| ()),
        CheckKind::Bus => crate::bus::bus_from_bytes(bytes).map(|_| ()),
        CheckKind::Human => crate::human::human_profile_from_bytes(bytes).map(|_| ()),
        CheckKind::ModelConfig => crate::bus::model_cfg::model_config_from_bytes(bytes).map(|_| ()),
        CheckKind::MapManifest => crate::map::map_from_bytes(bytes, None).map(|_| ()),
    }
}

#[cfg(test)]
#[path = "check/tests/unit.rs"]
mod tests;
