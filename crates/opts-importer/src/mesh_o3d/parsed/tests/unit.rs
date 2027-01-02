//! Tests of the record copies: the parser's model of a record, and the exact decode of a keyed one.

use super::super::tests::sample;
use super::super::*;
use opts_omsi::formats::o3d;

#[test]
fn parsed_from_record_inverts_the_copy() {
    let parsed = o3d::parse(&sample()).unwrap();
    let back = parsed_from_record(&mesh_from_parsed_o3d(&parsed));
    assert_eq!(back.vertices, parsed.vertices);
    assert_eq!(back.indices, parsed.indices);
    assert_eq!(back.face_materials, parsed.face_materials);
    assert_eq!(back.materials, parsed.materials);
    assert_eq!(back.transform, parsed.transform);
    assert_eq!(back.unknown_chunks, parsed.unknown_chunks);
}

#[test]
fn exact_decode_of_a_record_is_the_parsers() {
    let mut parsed = o3d::parse(&sample()).unwrap();
    parsed.encryption_key = Some(7);
    let mut expect = parsed.clone();
    let want = o3d::exact::decode(&mut expect).is_some();
    let mut rec = mesh_from_parsed_o3d(&parsed);
    assert_eq!(decode_exact_record(&mut rec), want);
    let want_pos: Vec<[f32; 3]> = expect
        .vertices
        .iter()
        .map(|v| v.position.to_array())
        .collect();
    let got_pos: Vec<[f32; 3]> = rec.vertices.iter().map(|v| v.position).collect();
    assert_eq!(got_pos, want_pos);
    assert_eq!(rec.exact_decoded, expect.exact_decoded);
}

#[test]
fn exact_decode_leaves_an_unkeyed_record_alone() {
    let mut rec = mesh_from_o3d_bytes(&sample()).unwrap();
    let before = rec.clone();
    assert!(!decode_exact_record(&mut rec));
    assert_eq!(rec, before);
}
