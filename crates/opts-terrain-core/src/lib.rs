//! The Bevy-free terrain core of OPTS (ISS-126 stage 1): the tile height grid and the height every
//! consumer samples, the carve under the drawn ground surfaces, the alignment of the terrain to
//! their outer edges, the terrain shaped to aligned splines, the ground-elevation query and the
//! centreline pose of a placed spline. The Bevy mesh builders stay in `opts-bevy` (`terrain`).
//! Specification: `docs/src/architecture/terrain-carving.md` and `terrain-rendering.md`.

/// Default side length of a map tile in metres (`docs/src/formats/map/tiles.md` Q-M01). Maps with
/// `[worldcoordinates]` lay their tiles out on Mercator rows instead
/// (`opts_core::formats::map::TileGrid`); a tile's size and cell come from the session's grid.
pub const TILE_SIZE_M: f32 = 300.0;

/// Default terrain grid cell size (60 cells per default tile).
pub const TERRAIN_CELL_M: f32 = TILE_SIZE_M / 60.0;

/// Clearance the carve leaves between a drawn ground surface and the terrain under it (m).
pub const CARVE_EPSILON_M: f32 = 0.03;
/// Deepest a vertex is lowered for one surface (m): terrain further above a surface is buried
/// content (a tunnel, a river bed, stale paving) and stays as authored.
pub const CARVE_COVER_M: f32 = 1.0;

mod align;
pub use align::{align_band, boundary_edges, boundary_edges_out, ALIGN_MAX_M};

mod carve;
pub use carve::carve_terrain;

mod carving;
use carving::*;

pub mod cut;
pub use cut::{spline_cut_triangles, TerrainCut};

mod clip;
pub use clip::{clip_to_triangle, cross2};

mod normals;
pub use normals::{field_normals, TileBeyond};

mod pose;
pub use pose::{height_offset, spline_pose, spline_stations, SplinePose};

mod query;
pub use query::GroundElevationQuery;

mod spline;
pub use spline::{spline_ground_triangles, CarveStats, GroundTriangle};

mod tile;
pub use tile::{terrain_height, TileTerrain};

use glam::{Vec2, Vec3};
use opts_core::formats::map::MapSplineInstance;
use opts_core::formats::scenery::SplineProfile;
