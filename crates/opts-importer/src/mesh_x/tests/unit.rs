//! Unit tests of `opts-importer/src/mesh_x.rs`.

use super::*;

/// A one-quad `.x` file with a named frame, a matrix and a material (the parser's sample).
const QUAD: &[u8] = b"xof 0303txt 0032\r\n\
Frame Root {\r\n  FrameTransformMatrix {\r\n\
1.0, 0.0, 0.0, 0.0,\r\n    0.0, 1.0, 0.0, 0.0,\r\n\
0.0, 0.0, 1.0, 0.0,\r\n    0.0, 0.0, 0.0, 1.0;;\r\n  }\r\n\
  Mesh Quad {\r\n    4;\r\n\
0.0; 0.0; 0.0;,\r\n    2.0; 0.0; 0.0;,\r\n    2.0; 2.0; 0.0;,\r\n    0.0; 2.0; 0.0;;\r\n\
1;\r\n    4; 0, 1, 2, 3;;\r\n\
MeshMaterialList {\r\n      1;\r\n      1;\r\n      0;\r\n\
  Material M {\r\n        1.0; 1.0; 1.0; 1.0;;\r\n        3.2;\r\n\
    0.0; 0.0; 0.0;;\r\n        0.0; 0.0; 0.0;;\r\n\
    TextureFilename { \"uvtest.bmp\"; }\r\n      }\r\n    }\r\n\
MeshTextureCoords {\r\n      4;\r\n\
  0.0; 1.0;,\r\n      1.0; 1.0;,\r\n      1.0; 0.0;,\r\n      0.0; 0.0;;\r\n    }\r\n\
  }\r\n}\r\n";

#[test]
fn the_frame_and_its_mesh_match_the_parser() {
    let parsed = x::parse_x(QUAD).unwrap();
    let r = mesh_from_x_bytes(QUAD).unwrap();
    assert_eq!(r.frames.len(), parsed.frames.len());
    let (f, p) = (&r.frames[0], &parsed.frames[0]);
    assert_eq!(f.name, p.name);
    assert_eq!(f.name.as_deref(), Some("Root"));
    assert_eq!(f.transform, p.transform);
    assert_eq!(f.children.len(), p.children.len());
    let (m, pm) = (&f.meshes[0], &p.meshes[0]);
    assert_eq!(m.name, pm.name);
    assert_eq!(m.indices, pm.indices);
    assert_eq!(m.face_materials, pm.face_materials);
}

#[test]
fn every_vertex_and_material_field_matches_the_parser() {
    let parsed = x::parse_x(QUAD).unwrap();
    let r = mesh_from_x_bytes(QUAD).unwrap();
    let (m, pm) = (&r.frames[0].meshes[0], &parsed.frames[0].meshes[0]);
    assert_eq!(m.vertices.len(), pm.vertices.len());
    for (rec, v) in m.vertices.iter().zip(&pm.vertices) {
        assert_eq!(rec.position, v.position.to_array());
        assert_eq!(rec.normal, v.normal.to_array());
        assert_eq!(rec.uv, v.uv.to_array());
    }
    let (mat, pmat) = (&m.materials[0], &pm.materials[0]);
    assert_eq!(mat.name, pmat.name);
    assert_eq!(mat.diffuse, pmat.diffuse);
    assert_eq!(mat.power, pmat.power);
    assert_eq!(mat.specular, pmat.specular);
    assert_eq!(mat.emissive, pmat.emissive);
    assert_eq!(mat.texture_filename, pmat.texture_filename);
    assert_eq!(mat.texture_filename.as_deref(), Some("uvtest.bmp"));
}

#[test]
fn the_file_level_lists_match_the_parser() {
    let parsed = x::parse_x(QUAD).unwrap();
    let r = mesh_from_parsed_x(&parsed);
    assert_eq!(r.top_level_meshes.len(), parsed.top_level_meshes.len());
    assert_eq!(r.global_materials.len(), parsed.global_materials.len());
    assert_eq!(r, mesh_from_x_bytes(QUAD).unwrap());
}

#[test]
fn bytes_that_are_not_an_x_file_are_an_error() {
    assert!(mesh_from_x_bytes(b"not a mesh").is_err());
}
