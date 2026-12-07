//! X submesh and combined X mesh conversion.

use super::*;

fn vertex(position: [f32; 3], normal: [f32; 3], uv: [f32; 2]) -> XVertexRecord {
    XVertexRecord {
        position,
        normal,
        uv,
    }
}

#[test]
fn test_x_submesh_conversion() {
    let submesh = XSubMeshRecord {
        name: Some("QuadSubMesh".to_string()),
        vertices: vec![
            vertex([0.0, 0.0, 1.5], [0.0, 0.0, 1.0], [0.0, 0.0]),
            vertex([1.0, 0.0, 1.5], [0.0, 0.0, 1.0], [1.0, 0.0]),
            vertex([1.0, 1.0, 1.5], [0.0, 0.0, 1.0], [1.0, 1.0]),
        ],
        indices: vec![[0, 1, 2]],
        face_materials: vec![0],
        materials: vec![XMaterialRecord::default()],
    };

    let mesh = x_submesh_record_to_bevy_mesh(&submesh);

    if let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    {
        assert_eq!(positions[0], [0.0, 0.0, -1.5]);
        assert_eq!(positions[1], [1.0, 0.0, -1.5]);
        assert_eq!(positions[2], [1.0, 1.0, -1.5]);
    } else {
        panic!("Missing ATTRIBUTE_POSITION");
    }

    if let Some(Indices::U32(idx)) = mesh.indices() {
        assert_eq!(idx, &[0, 2, 1]);
    } else {
        panic!("Missing Indices::U32");
    }
}

#[test]
fn test_x_mesh_combined_conversion() {
    let submesh1 = XSubMeshRecord {
        name: Some("Sub1".to_string()),
        vertices: vec![
            vertex([0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [0.0, 0.0]),
            vertex([1.0, 0.0, 1.0], [0.0, 1.0, 0.0], [1.0, 0.0]),
            vertex([0.0, 1.0, 1.0], [0.0, 1.0, 0.0], [0.0, 1.0]),
        ],
        indices: vec![[0, 1, 2]],
        face_materials: vec![0],
        materials: vec![XMaterialRecord::default()],
    };

    let submesh2 = XSubMeshRecord {
        name: Some("Sub2".to_string()),
        vertices: vec![
            vertex([2.0, 0.0, 2.0], [0.0, 1.0, 0.0], [0.0, 0.0]),
            vertex([3.0, 0.0, 2.0], [0.0, 1.0, 0.0], [1.0, 0.0]),
            vertex([2.0, 1.0, 2.0], [0.0, 1.0, 0.0], [0.0, 1.0]),
        ],
        indices: vec![[0, 1, 2]],
        face_materials: vec![0],
        materials: vec![XMaterialRecord::default()],
    };

    let x_mesh = XMeshRecord {
        frames: vec![XFrameRecord {
            name: Some("FrameA".to_string()),
            transform: None,
            meshes: vec![submesh2],
            children: Vec::new(),
        }],
        top_level_meshes: vec![submesh1],
        global_materials: Vec::new(),
    };

    let submeshes = x_mesh_record_to_bevy_meshes(&x_mesh);
    assert_eq!(submeshes.len(), 2);

    let combined = x_mesh_record_to_combined_bevy_mesh(&x_mesh).expect("Failed to combine meshes");

    if let Some(VertexAttributeValues::Float32x3(positions)) =
        combined.attribute(Mesh::ATTRIBUTE_POSITION)
    {
        assert_eq!(positions.len(), 6);
        assert_eq!(positions[0], [0.0, 0.0, -1.0]);
        assert_eq!(positions[3], [2.0, 0.0, -2.0]);
    } else {
        panic!("Missing combined positions");
    }

    if let Some(Indices::U32(idx)) = combined.indices() {
        assert_eq!(idx.len(), 6);
        // First submesh: [0, 2, 1]
        assert_eq!(&idx[0..3], &[0, 2, 1]);
        // Second submesh offset by 3: [3 + 0, 3 + 2, 3 + 1] = [3, 5, 4]
        assert_eq!(&idx[3..6], &[3, 5, 4]);
    } else {
        panic!("Missing combined indices");
    }
}
