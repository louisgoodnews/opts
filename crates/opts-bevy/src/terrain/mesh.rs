//! The terrain mesh of one tile, built from its height grid. The height function and the normals
//! are Bevy-free, in `opts-terrain-core`.

use bevy::mesh::Mesh;
use opts_model::MapTerrainRecord;
use opts_terrain_core::{field_normals, TileBeyond};

use crate::mesh::smooth_normal_mesh;

/// Builds the terrain mesh of one tile in absolute Bevy world coordinates, without neighbours.
///
/// `origin` is the tile's south-west corner in OMSI world metres `(east, north)`, `cell` its
/// terrain cell. With `uv_per_tile` the UVs span 0..1 over the tile (painted ground texture),
/// otherwise one unit per cell (a repeating base texture).
#[must_use]
pub fn build_terrain_mesh(
    terrain: &MapTerrainRecord,
    origin: (f32, f32),
    cell: f32,
    uv_per_tile: bool,
) -> Mesh {
    build_terrain_mesh_with(terrain, origin, cell, uv_per_tile, &TileBeyond::default())
}

/// [`build_terrain_mesh`] with the normals stitched to the held neighbours (see [`field_normals`]).
#[must_use]
pub fn build_terrain_mesh_with(
    terrain: &MapTerrainRecord,
    origin: (f32, f32),
    cell: f32,
    uv_per_tile: bool,
    beyond: &TileBeyond,
) -> Mesh {
    let dim = terrain.grid_cells as usize + 1;
    let mut positions = Vec::with_capacity(dim * dim);
    let mut uvs = Vec::with_capacity(dim * dim);
    for j in 0..dim {
        for i in 0..dim {
            let h = terrain.heights.get(j * dim + i).copied().unwrap_or(0.0);
            positions.push([origin.0 + i as f32 * cell, h, -(origin.1 + j as f32 * cell)]);
            if uv_per_tile {
                // One texture over the whole tile, row 0 at the north edge.
                let n = (dim - 1) as f32;
                uvs.push([i as f32 / n, 1.0 - j as f32 / n]);
            } else {
                uvs.push([i as f32, j as f32]);
            }
        }
    }
    let mut indices = Vec::with_capacity((dim - 1) * (dim - 1) * 6);
    for j in 0..dim - 1 {
        for i in 0..dim - 1 {
            let a = (j * dim + i) as u32;
            let b = a + 1;
            let c = a + dim as u32;
            let d = c + 1;
            indices.extend_from_slice(&[a, b, c, b, d, c]);
        }
    }
    let mut mesh = smooth_normal_mesh(positions, uvs, indices);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, field_normals(terrain, cell, beyond));
    mesh
}
