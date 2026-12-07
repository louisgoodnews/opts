//! Unit tests for `super` (`mesh.rs`): the billboard of the tree meshes.

mod tree_tests {
    use super::super::*;

    #[test]
    fn billboard_has_two_crossed_quads() {
        let m = tree_billboard_mesh(16.0, 18.0);
        assert_eq!(m.count_vertices(), 8);
        assert_eq!(m.indices().map(bevy::mesh::Indices::len), Some(12));
    }

    #[test]
    fn billboard_normals_are_crown_normals() {
        let m = tree_billboard_mesh(16.0, 18.0);
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) =
            m.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("positions");
        };
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(nrm)) =
            m.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            panic!("normals");
        };
        for (p, n) in pos.iter().zip(nrm) {
            let n = Vec3::from(*n);
            assert!((n.length() - 1.0).abs() < 1e-5);
            assert!((n.y - 0.8).abs() < 1e-5, "up component {n}");
            let outward = Vec3::new(p[0], 0.0, p[2]).normalize();
            assert!((Vec3::new(n.x, 0.0, n.z).dot(outward) - 0.6).abs() < 1e-5);
        }
    }

    #[test]
    fn billboard_material_draws_both_faces_without_normal_flip() {
        let m = tree_billboard_material(bevy::asset::Handle::default());
        assert!(!m.double_sided);
        assert_eq!(m.cull_mode, None);
        assert!(m.reflectance.abs() < f32::EPSILON);
        assert!(matches!(m.alpha_mode, bevy::prelude::AlphaMode::Mask(_)));
    }
}
