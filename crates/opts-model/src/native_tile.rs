//! The native map tile: the placed objects of one tile as OPTS saves them (TOML, UTF-8, LF).
//!
//! Only the parts the specs decide are in this schema ([content-maps.md](../../../docs/src/editor/content-maps.md),
//! [files-and-fidelity.md](../../../docs/src/editor/files-and-fidelity.md) §2 and §7): the objects,
//! one `[[object]]` table each, with stable `id_code`s and a schema version.
//!
//! Still open, and therefore not in this schema: splines, attachments, rules, terrain, water and
//! light maps. Their native layout waits for owner answers 1 and 2 of the strategy
//! ([implementation-strategy §7](../../../docs/src/editor/implementation-strategy.md)): persistent
//! spline IDs, and the PNG format of light maps and masks.

use serde::{Deserialize, Serialize};

/// Schema version written to every native tile file.
pub const NATIVE_TILE_SCHEMA: u32 = 1;

fn schema() -> u32 {
    NATIVE_TILE_SCHEMA
}

fn is_zero(v: &i32) -> bool {
    *v == 0
}

/// One scenery object placed on a native tile (`[[object]]`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NativeObject {
    /// Stable object identifier, kept from the source. Must be unique within the tile.
    pub id_code: u64,
    /// Path to the scenery file, relative to the project, with forward slashes.
    pub sco_file: String,
    /// Position in metres: X = easting, Y = northing, Z = elevation.
    pub position: [f32; 3],
    /// Heading (yaw) in degrees around the vertical axis.
    pub heading_deg: f32,
    /// Pitch in degrees; absent when the source did not give one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pitch_deg: Option<f32>,
    /// Roll in degrees; absent when the source did not give one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roll_deg: Option<f32>,
    /// Placement flag as the source gave it (typically 0). Its meaning is open; kept unchanged.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub flag: i32,
    /// Per-instance string variables, in file order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub string_vars: Vec<String>,
}

/// A native map tile: the objects it places.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NativeTile {
    /// File schema version.
    #[serde(default = "schema")]
    pub schema: u32,
    /// Placed objects, in file order.
    #[serde(default, rename = "object")]
    pub objects: Vec<NativeObject>,
}

impl Default for NativeTile {
    fn default() -> Self {
        Self {
            schema: NATIVE_TILE_SCHEMA,
            objects: Vec::new(),
        }
    }
}
