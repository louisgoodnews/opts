//! Unit tests of `opts-importer/src/scenery/surface.rs`.

use super::test_record as record;
use super::*;
use opts_omsi::formats::scenery::SceneryObject;

#[test]
fn an_empty_base_yields_an_empty_record() {
    let r = base_surface_from_parsed(&BaseSurface::from_meshes(&[]));
    assert!(r.is_empty());
}

#[test]
fn triangles_equal_the_parser_triangles() {
    // The parser's `Vec3` is named through a parsed light position (the importer has no
    // `glam` dependency); the triangle is three multiples of that point.
    let sco = SceneryObject::parse(b"[light_enh]\n1\n2\n3\n255\n128\n0\n0.5\nlamp\n").unwrap();
    let p = sco.lights[0].position;
    let parsed = BaseSurface::from_triangles(vec![[p, p * 2.0, p * 3.0]]);
    let r = base_surface_from_parsed(&parsed);
    assert_eq!(
        r.triangles,
        vec![[p.to_array(), (p * 2.0).to_array(), (p * 3.0).to_array()]]
    );
    assert!(!r.is_empty());
}

#[test]
fn records_give_the_parser_base_field_by_field() {
    let positions = [
        [-5.0, 0.0, -5.0],
        [5.0, 0.25, -5.0],
        [5.0, 0.0, 5.0],
        [-5.0, 1.0, 5.0],
    ];
    let rec = record(&positions, &[[0, 1, 2], [0, 2, 3], [9, 0, 1]]);
    let r = base_surface_from_records(std::slice::from_ref(&rec));
    let parsed = BaseSurface::from_meshes(&[parsed_from_record(&rec)]);
    assert_eq!(
        r.triangles.len(),
        2,
        "the out-of-range index drops its triangle"
    );
    assert_eq!(r, base_surface_from_parsed(&parsed));
    assert_eq!(parsed_base_surface(&r).triangles().len(), 2);
}
