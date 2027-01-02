//! Mesh builders of the terrain shaped to aligned splines (`docs/src/architecture/terrain-carving.md`
//! §10). The strips, their index and the height function are Bevy-free and live in
//! `opts-terrain-core` (`cut`); they are re-exported here at the old paths.

use super::{apply_field_normals, terrain_height, TileBeyond};
use crate::mesh::smooth_normal_mesh;
use bevy::prelude::*;
use opts_model::MapTerrainRecord;
use opts_terrain_core::cut::{plane_height, STEP_MIN_M};
pub use opts_terrain_core::cut::{spline_cut_triangles, TerrainCut};
use opts_terrain_core::{clip_to_triangle, cross2};

mod mesh;
pub use mesh::*;

#[cfg(test)]
#[path = "cut/tests/unit.rs"]
mod tests;
