//! The header, the placed objects and the traffic rules of a map tile (M-0177 S6b1-S6b2), as plain
//! values copied from the parser. The splines of the tile are [`crate::map_spline`] records and
//! its rules [`crate::map_tile_rules`] records; the attachments follow in S6b3.

use crate::map_spline::MapSplineInstanceRecord;
use crate::map_tile_rules::MapTrafficRuleRecord;

/// One scenery object placed on a tile (`[object]`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapObjectRecord {
    /// Object placement flag (typically 0).
    pub flag: i32,
    /// Relative path to the `.sco` file, as written.
    pub sco_file: String,
    /// Unique object identifier code.
    pub id_code: u64,
    /// Position in metres: X = easting, Y = northing, Z = elevation.
    pub position: [f32; 3],
    /// Heading (yaw) in degrees around the vertical axis.
    pub heading_deg: f32,
    /// Pitch angle in degrees (`None` in legacy version 10 tiles).
    pub pitch_deg: Option<f32>,
    /// Roll angle in degrees (`None` in legacy version 10 tiles).
    pub roll_deg: Option<f32>,
    /// Per-instance string variables, in file order.
    pub string_vars: Vec<String>,
}

/// A map tile as the scan sees it: its header flags, objects, splines and rules.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapTileRecord {
    /// Tile file format version (for example 14 or 10), when the file names one.
    pub version: Option<u32>,
    /// Whether the tile has a companion `.terrain` height grid.
    pub has_terrain: bool,
    /// Whether the tile has a companion `.water` water level.
    pub has_water: bool,
    /// Whether variable terrain is enabled.
    pub has_variable_terrain: bool,
    /// Whether the variable terrain lightmap is enabled.
    pub has_variable_terrain_lightmap: bool,
    /// ID codes of the splines marked `[spline_terrain_align]` (or `_2`), in file order.
    pub terrain_aligned: Vec<u64>,
    /// Placed scenery objects, in file order.
    pub objects: Vec<MapObjectRecord>,
    /// Placed spline segments, in file order.
    pub splines: Vec<MapSplineInstanceRecord>,
    /// Traffic rules declared on splines and objects, in file order.
    pub rules: Vec<MapTrafficRuleRecord>,
    /// Records the parser could not use and left out, with their line numbers.
    pub warnings: Vec<String>,
    /// `[varparent]` links: `(index into objects, parent id code)`.
    pub var_parents: Vec<(usize, u64)>,
}
