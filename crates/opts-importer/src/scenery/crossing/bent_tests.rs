//! The bent objects: their helpers and paths move over a base as the parser's `bent` moves
//! them, on the records (S9c, S9d).

use super::tests::{square, QUAD};
use super::*;
use crate::scenery::surface::{
    base_surface_from_records, parsed_base_surface, test_record as record,
};
use opts_model::{ScenePathRecord, SplineHelperRecord};
use opts_omsi::formats::scenery::{SceneryObject, ScoSplineHelper};

#[test]
fn a_bent_object_moves_its_helpers_as_the_parser_does() {
    let base = base_surface_from_records(&[record(&square(2.0), &QUAD)]);
    let mut sco = SceneryRecord::default();
    sco.spline_helpers.push(SplineHelperRecord {
        profile_file: String::new(),
        position: [1.0, 2.0, 3.0],
        rotation_deg: 0.0,
        extra: Vec::new(),
    });
    let bent = bent_scenery(&sco, &base);
    let want = SceneryObject {
        spline_helpers: sco.spline_helpers.iter().map(parsed_helper).collect(),
        ..SceneryObject::default()
    }
    .bent(&parsed_base_surface(&base));
    assert_eq!(
        bent.spline_helpers[0].position,
        want.spline_helpers[0].position.to_array()
    );
    assert!((bent.spline_helpers[0].position[2] - 5.0).abs() < 1e-5);
    assert!(bent.paths.is_empty());
}

#[test]
fn a_parsed_object_bent_on_the_copies_equals_the_parser_bend() {
    let base = base_surface_from_records(&[record(&square(2.0), &QUAD)]);
    let sco = SceneryObject {
        paths: vec![parsed_path(&ScenePathRecord {
            start: [0.0, 0.0, 1.0],
            heading_deg: 30.0,
            radius_m: 100.0,
            length_m: 20.0,
            slope_start: 0.0,
            slope_end: 0.0,
            path_type: 1,
            width_m: 2.0,
            direction: 2,
            extra: Some(3),
            traffic_light_index: Some(0),
            approach_distance_m: Some(10.0),
            switch_position: None,
        })],
        spline_helpers: vec![ScoSplineHelper {
            profile_file: "arm.sli".into(),
            position: glam::Vec3::new(1.0, 2.0, 3.0),
            rotation_deg: 5.0,
            extra: vec![0.5],
        }],
        ..SceneryObject::default()
    };
    assert_eq!(
        bent_parsed_scenery(&sco, &base),
        sco.bent(&parsed_base_surface(&base))
    );
}

#[test]
fn a_bent_object_bends_its_paths_as_the_parser_does() {
    let base = base_surface_from_records(&[record(&square(2.0), &QUAD)]);
    let path = ScenePathRecord {
        start: [0.0, 0.0, 1.0],
        heading_deg: 0.0,
        radius_m: 0.0,
        length_m: 20.0,
        slope_start: 0.0,
        slope_end: 0.0,
        path_type: 0,
        width_m: 3.0,
        direction: 0,
        extra: None,
        traffic_light_index: None,
        approach_distance_m: None,
        switch_position: None,
    };
    let sco = SceneryRecord {
        paths: vec![path.clone()],
        ..SceneryRecord::default()
    };
    let bent = bent_scenery(&sco, &base);
    let want = SceneryObject {
        paths: vec![parsed_path(&path)],
        ..SceneryObject::default()
    }
    .bent(&parsed_base_surface(&base));
    assert_eq!(bent.paths, vec![path_from_sco(&want.paths[0])]);
    assert!(
        (bent.paths[0].start[2] - 3.0).abs() < 1e-5,
        "start 1 m plus base 2 m"
    );
    assert!(bent.spline_helpers.is_empty());
}
