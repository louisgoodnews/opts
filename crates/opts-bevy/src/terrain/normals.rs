//! Writes the terrain's field normals into a Bevy mesh (M-0025 Phase B). The normals themselves
//! are Bevy-free (`opts-terrain-core`, `normals`).

use bevy::mesh::{Mesh, VertexAttributeValues};
use opts_model::MapTerrainRecord;
use opts_terrain_core::{field_normals, TileBeyond};

/// Writes the field normals of a tile's grid over the first normals of `mesh`. The grid's vertices
/// come first in the terrain meshes (plain and cut), so the vertices after them keep theirs.
pub fn apply_field_normals(
    mesh: &mut Mesh,
    terrain: &MapTerrainRecord,
    cell: f32,
    beyond: &TileBeyond,
) {
    let normals = field_normals(terrain, cell, beyond);
    if let Ok(Some(VertexAttributeValues::Float32x3(values))) =
        mesh.try_attribute_mut_option(Mesh::ATTRIBUTE_NORMAL)
    {
        for (value, normal) in values.iter_mut().zip(normals) {
            *value = normal;
        }
    }
}
