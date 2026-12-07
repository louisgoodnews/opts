//! Bevy meshes from an `.o3d` record: the OMSI-to-Bevy conversion of an `.o3d` mesh (M-0177 S9a).
//! The conversion is the one of the parsed mesh before the move: Z negated, winding reversed.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use opts_core::formats::o3d::O3d;
use opts_importer::mesh_o3d::mesh_from_parsed_o3d;
use opts_model::O3dRecord;

/// Converts an `.o3d` record into a native Bevy [`Mesh`].
///
/// Converts vertex positions, surface normals, and texture coordinates from OMSI
/// left-handed Y-up space to Bevy right-handed Y-up space by negating the $Z$ component
/// and reversing triangle vertex indices.
#[must_use]
pub fn o3d_record_to_bevy_mesh(o: &O3dRecord) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );

    let mut positions = Vec::with_capacity(o.vertices.len());
    let mut normals = Vec::with_capacity(o.vertices.len());
    let mut uvs = Vec::with_capacity(o.vertices.len());
    let mut colors = Vec::with_capacity(o.vertices.len());
    let mut has_colors = false;

    for v in &o.vertices {
        // Negate Z for left-handed -> right-handed conversion
        positions.push([v.position[0], v.position[1], -v.position[2]]);
        normals.push([v.normal[0], v.normal[1], -v.normal[2]]);
        uvs.push([v.uv[0], v.uv[1]]);

        if let Some(c) = v.color {
            has_colors = true;
            let normalized = if c[0] > 1.0 || c[1] > 1.0 || c[2] > 1.0 || c[3] > 1.0 {
                [c[0] / 255.0, c[1] / 255.0, c[2] / 255.0, c[3] / 255.0]
            } else {
                c
            };
            colors.push(normalized);
        } else {
            colors.push([1.0, 1.0, 1.0, 1.0]);
        }
    }

    // Invert triangle winding (i0, i1, i2 -> i0, i2, i1) to preserve CCW front-faces
    let mut indices = Vec::with_capacity(o.indices.len() * 3);
    for tri in &o.indices {
        indices.push(tri[0]);
        indices.push(tri[2]);
        indices.push(tri[1]);
    }

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);

    if has_colors {
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    }

    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// [`o3d_record_to_bevy_mesh`] of a parsed `.o3d` mesh. A boundary shim for the callers that
/// still hold the parser's `O3d`: the mesh is copied into the record first.
#[must_use]
pub fn o3d_to_bevy_mesh(o3d: &O3d) -> Mesh {
    o3d_record_to_bevy_mesh(&mesh_from_parsed_o3d(o3d))
}
