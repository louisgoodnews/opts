//! Native content pack manifests (`pack.toml`, `vehicle.toml`, `parts/*.toml`).
//!
//! Canonical TOML schema ([ADR-0014](../../../docs/src/adr/0014-data-model-separation.md),
//! decision `D-P23-1`). Every vehicle requires a `.vbl` behaviour source from day one
//! (`D-P23-2`), and large drop-in packs live under the gitignored `/assets/packs/` mount
//! (`D-P23-3`).

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Current native pack schema version.
pub const PACK_SCHEMA: u32 = 1;
/// File name of the pack root manifest.
pub const PACK_FILE: &str = "pack.toml";
/// File name of a vehicle manifest inside its folder.
pub const VEHICLE_FILE: &str = "vehicle.toml";

/// Validation or parsing error for native pack manifests.
#[derive(Debug, Error)]
pub enum PackError {
    /// Failed to parse TOML content.
    #[error("invalid pack TOML: {0}")]
    Toml(#[from] toml::de::Error),
    /// Failed to serialize TOML content.
    #[error("failed to serialize pack TOML: {0}")]
    Serialize(#[from] toml::ser::Error),
    /// Schema version is unsupported.
    #[error("unsupported pack format_version {found}; expected {expected}")]
    UnsupportedVersion {
        /// Version found in the manifest.
        found: u32,
        /// Version supported by this build.
        expected: u32,
    },
    /// Required identifier field is empty or whitespace.
    #[error("field '{0}' must not be empty")]
    EmptyField(&'static str),
    /// A pack-relative path escapes the pack root or is absolute.
    #[error("invalid pack-relative path '{0}'")]
    InvalidPath(String),
    /// Two parts share the same UUID.
    #[error("duplicate part uuid '{0}'")]
    DuplicateUuid(String),
    /// A UUID listed in `expected_uuids` was not found in the supplied parts.
    #[error("missing expected part uuid '{0}'")]
    MissingUuid(String),
}

/// Typed vehicle class (eliminates untyped string typos such as `"buse"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VehicleKind {
    /// Rigid or articulated road bus.
    Bus,
    /// Trolleybus using overhead wires.
    Trolleybus,
    /// Streetcar or light-rail tram.
    Tram,
    /// Heavy or regional rail vehicle.
    Rail,
}

/// Explicit coordinate axes declared by a pack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackAxes {
    /// Up axis (expected `"+Y"`).
    pub up: String,
    /// Forward axis in exported glTF files (expected `"+Z"`).
    pub gltf_forward: String,
    /// Forward axis in Bevy world space (expected `"-Z"`).
    pub bevy_forward: String,
}

/// Subdirectory roots inside a native content pack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackRoots {
    /// Relative folder containing vehicle manifests.
    pub vehicles: String,
    /// Relative folder containing shared `.glb` meshes, textures, and audio.
    pub assets: String,
    /// Relative folder containing shared `.vbl` stdlib modules.
    pub scripts: String,
    /// Relative folder containing livery repaints.
    pub repaints: String,
}

/// Root manifest (`pack.toml`) describing a drop-in native content pack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackManifest {
    /// Stable pack identifier (for example `"flight_fleet"`).
    pub id: String,
    /// Author or maker label.
    pub maker: String,
    /// Manifest format version (`PACK_SCHEMA`).
    pub format_version: u32,
    /// Explicit axis convention.
    pub axes: PackAxes,
    /// Relative subdirectory roots.
    pub roots: PackRoots,
}

/// Behaviour script references for a native vehicle (`D-P23-2`: `.vbl` required).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VehicleBehaviour {
    /// Pack-relative path to the authoritative `.vbl` source file.
    pub source: String,
    /// Optional pack-relative path to native acoustic room/portal data (`D-P23-4`).
    #[serde(default)]
    pub acoustics: Option<String>,
}

/// Attachment binding a child part manifest to a named slot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartAttachment {
    /// Pack- or vehicle-relative path to the child part manifest.
    pub part: String,
    /// Named slot on the parent part.
    pub slot: String,
    /// Logical parent part name.
    pub parent: String,
}

/// Vehicle manifest (`vehicle.toml`) for a native content pack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VehicleManifest {
    /// Deterministic UUIDv5 identifying the vehicle.
    pub uuid: String,
    /// Short vehicle identifier within the pack.
    pub id: String,
    /// Typed vehicle class.
    pub kind: VehicleKind,
    /// Display name shown in menus.
    pub badge: String,
    /// Default registration plate.
    pub plate: String,
    /// Default repaint folder name under `repaints/<id>/`.
    pub default_repaint: String,
    /// Behaviour script binding (must reference a `.vbl` source).
    pub behaviour: VehicleBehaviour,
    /// UUIDs of every part expected to be loaded for this vehicle.
    #[serde(default)]
    pub expected_uuids: Vec<String>,
    /// Path to the root part manifest.
    pub root_part: String,
    /// Additional attached parts (articulation joints, trailers, trolley poles).
    #[serde(default)]
    pub attachments: Vec<PartAttachment>,
}
