//! Faces with a non-finite vertex are left out of the per-material meshes.

use super::*;
use bevy::math::{Vec2, Vec3};
use opts_model::{MeshVertexLayout, O3dRecord, O3dVertexRecord};

fn vertex(p: Vec3) -> O3dVertexRecord {
    O3dVertexRecord {
        position: p.to_array(),
        normal: Vec3::Y.to_array(),
        uv: Vec2::ZERO.to_array(),
        color: None,
    }
}

#[test]
fn faces_with_non_finite_vertices_are_skipped() {
    let o = O3dRecord {
        version: 1,
        vertices: vec![
            vertex(Vec3::ZERO),
            vertex(Vec3::X),
            vertex(Vec3::Z),
            vertex(Vec3::new(f32::INFINITY, 0.0, 0.0)),
        ],
        indices: vec![[0, 1, 2], [0, 1, 3]],
        face_materials: vec![0, 0],
        vertex_layout: MeshVertexLayout::Standard,
        ..O3dRecord::default()
    };
    let meshes = o3d_to_bevy_meshes_by_material_slots(&o, None);
    assert_eq!(meshes.len(), 1);
    let n = meshes[0].1.indices().map_or(0, bevy::mesh::Indices::len);
    assert_eq!(n, 3, "only the finite triangle remains");
}
