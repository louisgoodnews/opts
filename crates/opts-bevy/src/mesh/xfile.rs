//! Meshes from DirectX .x files: sub-meshes and frame lists on the records (M-0177 S9a), the
//! combined mesh, and the parser entry. The functions that take a parsed `XMesh` or `XSubMesh`
//! copy it into the record first; they remain for the callers not yet moved.

use bevy::asset::RenderAssetUsages;
use bevy::math::Vec3;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use opts_core::formats::x::{XMesh, XSubMesh};
use opts_importer::mesh_x::{mesh_from_parsed_x, sub_mesh_from};
use opts_model::{XFrameRecord, XMeshRecord, XSubMeshRecord};

mod combined;
mod frames;
mod parse;
mod smooth;

pub use combined::{x_mesh_record_to_combined_bevy_mesh, x_mesh_to_combined_bevy_mesh};
pub use parse::{parse_mesh_file, parse_mesh_records};
pub use smooth::smooth_normal_mesh;

/// Converts a single DirectX sub-mesh record into a native Bevy [`Mesh`].
///
/// Applies the same left-to-right handed conversion, negating $Z$ on positions and normals
/// and reversing index winding order.
#[must_use]
pub fn x_submesh_record_to_bevy_mesh(submesh: &XSubMeshRecord) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );

    let mut positions = Vec::with_capacity(submesh.vertices.len());
    let mut normals = Vec::with_capacity(submesh.vertices.len());
    let mut uvs = Vec::with_capacity(submesh.vertices.len());

    for v in &submesh.vertices {
        positions.push([v.position[0], v.position[1], -v.position[2]]);
        normals.push([v.normal[0], v.normal[1], -v.normal[2]]);
        uvs.push(v.uv);
    }

    let mut indices = Vec::with_capacity(submesh.indices.len() * 3);
    for tri in &submesh.indices {
        indices.push(tri[0]);
        indices.push(tri[2]);
        indices.push(tri[1]);
    }

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// [`x_submesh_record_to_bevy_mesh`] of a parsed sub-mesh (a boundary shim: the sub-mesh is
/// copied into the record first).
#[must_use]
pub fn x_submesh_to_bevy_mesh(submesh: &XSubMesh) -> Mesh {
    x_submesh_record_to_bevy_mesh(&sub_mesh_from(submesh))
}

/// Converts all sub-meshes in an `.x` mesh record into a flat list of Bevy [`Mesh`] assets.
#[must_use]
pub fn x_mesh_record_to_bevy_meshes(x_mesh: &XMeshRecord) -> Vec<Mesh> {
    let mut meshes = Vec::new();

    for top_mesh in &x_mesh.top_level_meshes {
        meshes.push(x_submesh_record_to_bevy_mesh(top_mesh));
    }

    for frame in &x_mesh.frames {
        collect_frame_meshes(frame, &mut meshes);
    }

    meshes
}

fn collect_frame_meshes(frame: &XFrameRecord, meshes: &mut Vec<Mesh>) {
    for mesh in &frame.meshes {
        meshes.push(x_submesh_record_to_bevy_mesh(mesh));
    }
    for child in &frame.children {
        collect_frame_meshes(child, meshes);
    }
}

/// [`x_mesh_record_to_bevy_meshes`] of a parsed `.x` mesh (a boundary shim: the mesh is copied
/// into the record first).
#[must_use]
pub fn x_mesh_to_bevy_meshes(x_mesh: &XMesh) -> Vec<Mesh> {
    x_mesh_record_to_bevy_meshes(&mesh_from_parsed_x(x_mesh))
}
