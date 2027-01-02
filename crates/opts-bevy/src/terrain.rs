//! Terrain height grids (`.map.terrain`) → Bevy meshes, the carve under drawn ground surfaces,
//! and the one height function every consumer samples
//! (`docs/src/architecture/terrain-carving.md`).
//!
//! The Bevy-free terrain core (height grid, carve, alignment, aligned-spline strips, ground query)
//! is `opts-terrain-core`; this module re-exports it at the old paths and keeps the Bevy side:
//! the mesh builders and the material.

use bevy::asset::Handle;
use bevy::image::Image;
use bevy::pbr::StandardMaterial;
use bevy::render::render_resource::Face;

pub use opts_terrain_core::{
    align_band, boundary_edges, boundary_edges_out, carve_terrain, field_normals,
    spline_cut_triangles, spline_ground_triangles, terrain_height, CarveStats, GroundTriangle,
    TerrainCut, TileBeyond, TileTerrain, ALIGN_MAX_M, CARVE_COVER_M, CARVE_EPSILON_M,
    TERRAIN_CELL_M, TILE_SIZE_M,
};

pub mod cut;
pub use cut::{build_cut_terrain_mesh, build_cut_terrain_mesh_with};

mod mesh;
pub use mesh::*;

mod normals;
pub use normals::*;

#[must_use]
pub fn terrain_material(texture: Option<Handle<Image>>) -> StandardMaterial {
    StandardMaterial {
        base_color_texture: texture,
        perceptual_roughness: 0.95,
        metallic: 0.0,
        cull_mode: Some(Face::Back),
        ..Default::default()
    }
}

#[cfg(test)]
#[path = "terrain/tests/unit.rs"]
pub(super) mod tests;
