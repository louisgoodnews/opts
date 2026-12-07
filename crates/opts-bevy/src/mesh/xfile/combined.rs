//! The `.x` mesh merged into one Bevy [`Mesh`] (M-0177 S9a): the sub-meshes of the record, one
//! buffer each, joined with their indices offset.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use opts_core::formats::x::XMesh;
use opts_importer::mesh_x::mesh_from_parsed_x;
use opts_model::XMeshRecord;

use super::x_mesh_record_to_bevy_meshes;

/// Converts an `.x` mesh record into a single combined Bevy [`Mesh`] by merging sub-meshes.
///
/// Returns `None` if the input contains zero geometry.
#[must_use]
pub fn x_mesh_record_to_combined_bevy_mesh(x_mesh: &XMeshRecord) -> Option<Mesh> {
    let submeshes = x_mesh_record_to_bevy_meshes(x_mesh);
    if submeshes.is_empty() {
        return None;
    }
    if submeshes.len() == 1 {
        return submeshes.into_iter().next();
    }

    // Merge multiple submeshes into a single mesh
    let mut combined = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );

    let mut all_positions = Vec::new();
    let mut all_normals = Vec::new();
    let mut all_uvs = Vec::new();
    let mut all_indices = Vec::new();

    for mesh in submeshes {
        let base_index = all_positions.len() as u32;

        if let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        {
            all_positions.extend_from_slice(pos);
        }

        if let Some(bevy::mesh::VertexAttributeValues::Float32x3(norms)) =
            mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        {
            all_normals.extend_from_slice(norms);
        }

        if let Some(bevy::mesh::VertexAttributeValues::Float32x2(uvs)) =
            mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        {
            all_uvs.extend_from_slice(uvs);
        }

        if let Some(Indices::U32(idx)) = mesh.indices() {
            for i in idx {
                all_indices.push(base_index + i);
            }
        }
    }

    combined.insert_attribute(Mesh::ATTRIBUTE_POSITION, all_positions);
    combined.insert_attribute(Mesh::ATTRIBUTE_NORMAL, all_normals);
    combined.insert_attribute(Mesh::ATTRIBUTE_UV_0, all_uvs);
    combined.insert_indices(Indices::U32(all_indices));

    Some(combined)
}

/// [`x_mesh_record_to_combined_bevy_mesh`] of a parsed `.x` mesh (a boundary shim).
#[must_use]
pub fn x_mesh_to_combined_bevy_mesh(x_mesh: &XMesh) -> Option<Mesh> {
    x_mesh_record_to_combined_bevy_mesh(&mesh_from_parsed_x(x_mesh))
}
