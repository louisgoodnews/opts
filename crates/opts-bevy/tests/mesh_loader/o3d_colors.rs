//! O3D vertex colours become mesh colour attributes.

use super::*;

#[test]
fn test_o3d_vertex_colors() {
    let vertices = vec![
        O3dVertexRecord {
            position: [0.0, 0.0, 0.0],
            normal: [0.0, 1.0, 0.0],
            uv: [0.0, 0.0],
            color: Some([255.0, 0.0, 128.0, 255.0]),
        },
        O3dVertexRecord {
            position: [1.0, 0.0, 0.0],
            normal: [0.0, 1.0, 0.0],
            uv: [1.0, 0.0],
            color: Some([0.0, 255.0, 0.0, 255.0]),
        },
        O3dVertexRecord {
            position: [0.0, 1.0, 0.0],
            normal: [0.0, 1.0, 0.0],
            uv: [0.0, 1.0],
            color: Some([0.0, 0.0, 255.0, 255.0]),
        },
    ];

    let o3d = O3dRecord {
        version: 1,
        vertices,
        indices: vec![[0, 1, 2]],
        face_materials: vec![0],
        ..O3dRecord::default()
    };

    let mesh = o3d_record_to_bevy_mesh(&o3d);

    if let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
        assert_eq!(colors.len(), 3);
        assert!((colors[0][0] - 1.0).abs() < 1e-4);
        assert!((colors[0][1] - 0.0).abs() < 1e-4);
        assert!((colors[0][2] - 128.0 / 255.0).abs() < 1e-4);
        assert!((colors[0][3] - 1.0).abs() < 1e-4);
    } else {
        panic!("Expected ATTRIBUTE_COLOR when vertex color is present");
    }
}
