//! Tests for the `.o3d` mesh importer: field-by-field against the parser, on a synthetic sample.

use super::*;

/// The self-authored v1 sample of the parser's tests (3 vertices, 1 face, 1 material, identity
/// matrix), built byte by byte. Synthetic: no OMSI asset is used.
pub(super) fn sample() -> Vec<u8> {
    let mut b = vec![0x84, 0x19, 0x01, 0x17];
    b.extend_from_slice(&3u16.to_le_bytes());
    for i in 0..3 {
        for f in [i as f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0] {
            b.extend_from_slice(&f.to_le_bytes());
        }
    }
    b.push(0x49);
    for v in [1u16, 0, 2, 1, 0] {
        b.extend_from_slice(&v.to_le_bytes());
    }
    b.push(0x26);
    b.extend_from_slice(&1u16.to_le_bytes());
    for f in [0.8f32, 0.8, 0.8, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 96.0] {
        b.extend_from_slice(&f.to_le_bytes());
    }
    b.push(8);
    b.extend_from_slice(b"test.bmp");
    b.push(0x79);
    for i in 0..16 {
        let f = if i % 5 == 0 { 1.0f32 } else { 0.0 };
        b.extend_from_slice(&f.to_le_bytes());
    }
    b
}

#[test]
fn every_buffer_field_matches_the_parser() {
    let parsed = o3d::parse(&sample()).unwrap();
    let r = mesh_from_o3d_bytes(&sample()).unwrap();
    assert_eq!(
        (r.version, r.header_flags),
        (parsed.version, parsed.header_flags)
    );
    assert_eq!(r.vertices.len(), parsed.vertices.len());
    for (rec, v) in r.vertices.iter().zip(&parsed.vertices) {
        assert_eq!(rec.position, v.position.to_array());
        assert_eq!(rec.normal, v.normal.to_array());
        assert_eq!(rec.uv, v.uv.to_array());
        assert_eq!(rec.color, v.color);
    }
    assert_eq!(r.vertices[2].position, [2.0, 0.0, 0.0]);
    assert_eq!(r.indices, parsed.indices);
    assert_eq!(r.face_materials, parsed.face_materials);
    assert_eq!(r.transform, parsed.transform);
    assert_eq!(r.encryption_key, parsed.encryption_key);
    assert_eq!(r.exact_decoded, parsed.exact_decoded);
    assert!(r.unknown_chunks.is_empty() && parsed.unknown_chunks.is_empty());
}

#[test]
fn the_material_matches_the_parser() {
    let parsed = o3d::parse(&sample()).unwrap();
    let r = mesh_from_o3d_bytes(&sample()).unwrap();
    let (m, p) = (&r.materials[0], &parsed.materials[0]);
    assert_eq!(m.diffuse, p.diffuse);
    assert_eq!(m.specular, p.specular);
    assert_eq!(m.emissive, p.emissive);
    assert_eq!(m.power, p.power);
    assert_eq!(m.textures, p.textures);
    assert_eq!(m.textures, ["test.bmp"]);
}

#[test]
fn the_layout_is_the_one_the_parser_decides() {
    let parsed = o3d::parse(&sample()).unwrap();
    let r = mesh_from_o3d_bytes(&sample()).unwrap();
    assert_eq!(r.vertex_layout, layout_from(parsed.vertex_layout()));
}

#[test]
fn each_parser_layout_maps_to_its_own_variant() {
    assert_eq!(
        layout_from(VertexLayout::Standard),
        MeshVertexLayout::Standard
    );
    assert_eq!(
        layout_from(VertexLayout::RecomputedNormals),
        MeshVertexLayout::RecomputedNormals
    );
    assert_eq!(
        layout_from(VertexLayout::AxisCycled),
        MeshVertexLayout::AxisCycled
    );
    assert_eq!(
        layout_from(VertexLayout::Unreadable),
        MeshVertexLayout::Unreadable
    );
}

#[test]
fn bytes_that_are_not_an_o3d_are_an_error() {
    assert!(mesh_from_o3d_bytes(b"not a mesh").is_err());
}

/// A `0x54` payload: one bone `Hip` with two `(vertex, weight)` entries, laid out as the parser
/// reads it (count, then name length, name, entry count and six bytes per entry).
fn bone_chunk() -> Vec<u8> {
    let mut d = 1u16.to_le_bytes().to_vec();
    d.push(3);
    d.extend_from_slice(b"Hip");
    d.extend_from_slice(&2u16.to_le_bytes());
    for (v, w) in [(0u16, 0.5f32), (2, 1.0)] {
        d.extend_from_slice(&v.to_le_bytes());
        d.extend_from_slice(&w.to_le_bytes());
    }
    d
}

#[test]
fn the_bone_influences_match_the_parser() {
    let mut parsed = o3d::parse(&sample()).expect("sample");
    assert!(bone_influences_from(&mesh_from_parsed_o3d(&parsed)).is_none());
    parsed.unknown_chunks.push(UnknownChunk {
        tag: TAG_BONE_WEIGHTS,
        data: bone_chunk(),
    });
    let bones = bone_influences_from(&mesh_from_parsed_o3d(&parsed)).expect("bones");
    let expected: Vec<_> = parsed
        .bone_influences()
        .expect("bones")
        .iter()
        .map(bone_from)
        .collect();
    assert_eq!(bones, expected);
    assert_eq!(bones[0].name, "Hip");
    assert_eq!(bones[0].entries, vec![(0, 0.5), (2, 1.0)]);
}
