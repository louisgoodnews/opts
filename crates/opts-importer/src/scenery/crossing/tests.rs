//! Field-by-field parity of the crossing copies with the parser's own algorithms (S9c).

use super::*;
use crate::mesh_o3d::{bend_record, mesh_from_parsed_o3d};
use crate::scenery::surface::{
    base_surface_from_records, parsed_base_surface, test_record as record,
};
use glam::Vec3;
use opts_omsi::formats::scenery::ScoSplineHelper;

const QUAD: [[u32; 3]; 2] = [[0, 1, 2], [0, 2, 3]];

/// A square of side 10 m centred on the origin, at height `y`.
fn square(y: f32) -> [[f32; 3]; 4] {
    [
        [-5.0, y, -5.0],
        [5.0, y, -5.0],
        [5.0, y, 5.0],
        [-5.0, y, 5.0],
    ]
}

/// A 2 m square at height `y`: a kerb (level, inside the ground band) or a roof (too high).
fn small_square(y: f32) -> [[f32; 3]; 4] {
    [
        [-1.0, y, -1.0],
        [1.0, y, -1.0],
        [1.0, y, 1.0],
        [-1.0, y, 1.0],
    ]
}

/// The meshes of a crossing: a level kerb, a roof 5 m up and a vertical wall (not ground).
fn crossing_meshes() -> Vec<O3dRecord> {
    vec![
        record(&small_square(0.5), &QUAD),
        record(&small_square(5.0), &QUAD),
        record(
            &[[0.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 2.0]],
            &[[0, 1, 2]],
        ),
    ]
}

#[test]
fn ground_faces_match_the_parser_over_a_flat_base() {
    let base_mesh = record(&square(0.0), &QUAD);
    let base = base_surface_from_records(std::slice::from_ref(&base_mesh));
    let meshes = crossing_meshes();
    let parsed: Vec<O3d> = meshes.iter().map(parsed_from_record).collect();
    let want = crossing_ground_faces(&parsed, Some(&parsed_base_surface(&base)));
    let got = crossing_ground_faces_of(&meshes, Some(&base));
    assert_eq!(
        got.len(),
        2,
        "the kerb's two faces are ground; roof and wall are not"
    );
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(&want) {
        assert_eq!(*g, w.map(|v| v.to_array()));
    }
}

#[test]
fn ground_faces_without_a_base_match_the_parser() {
    let meshes = crossing_meshes();
    let parsed: Vec<O3d> = meshes.iter().map(parsed_from_record).collect();
    let want = crossing_ground_faces(&parsed, None);
    let got = crossing_ground_faces_of(&meshes, None);
    assert_eq!(got.len(), want.len());
    assert_eq!(
        got.first(),
        want.first().map(|f| f.map(|v| v.to_array())).as_ref()
    );
}

#[test]
fn bend_raises_each_vertex_as_the_parser_bends_it() {
    // One raised triangle covering the kerb: every vertex is raised by 2 m.
    let base = base_surface_from_records(&[record(
        &[[-5.0, 2.0, -5.0], [5.0, 2.0, -5.0], [0.0, 2.0, 5.0]],
        &[[0, 1, 2]],
    )]);
    let kerb = record(
        &[[0.0, 0.5, 0.0], [1.0, 0.5, 0.0], [0.0, 0.5, 1.0]],
        &[[0, 1, 2]],
    );
    let mut bent = kerb.clone();
    bend_record(&base, &mut bent);

    let mut parsed = parsed_from_record(&kerb);
    parsed_base_surface(&base).bend_mesh(&mut parsed);
    let want = mesh_from_parsed_o3d(&parsed);
    let got: Vec<[f32; 3]> = bent.vertices.iter().map(|v| v.position).collect();
    let expected: Vec<[f32; 3]> = want.vertices.iter().map(|v| v.position).collect();
    assert_eq!(got, expected);
    assert!(
        (got[0][1] - 2.5).abs() < 1e-5,
        "raised by the base height 2.0: {}",
        got[0][1]
    );
    assert_eq!(bent.vertex_layout, want.vertex_layout);
}

#[test]
fn a_bent_object_moves_its_helpers_as_the_parser_does() {
    let base = base_surface_from_records(&[record(&square(2.0), &QUAD)]);
    let mut sco = SceneryObject::default();
    sco.spline_helpers.push(ScoSplineHelper {
        profile_file: String::new(),
        position: Vec3::new(1.0, 2.0, 3.0),
        rotation_deg: 0.0,
        extra: Vec::new(),
    });
    let bent = bent_scenery(&sco, &base);
    let want = sco.bent(&parsed_base_surface(&base));
    assert_eq!(
        bent.spline_helpers[0].position,
        want.spline_helpers[0].position
    );
    assert!((bent.spline_helpers[0].position.z - 5.0).abs() < 1e-5);
    assert!(bent.paths.is_empty());
}
