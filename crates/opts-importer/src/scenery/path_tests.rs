//! Field-by-field parity of the path and spline-arm copies with the parser's values (S9d).

use super::path::*;
use crate::scenery::scenery_from_object;
use glam::Vec3;
use opts_omsi::formats::scenery::{SceneryObject, ScoPath, ScoSplineHelper};

/// A lane with every field set to a value that differs from the defaults.
fn full_path() -> ScoPath {
    ScoPath {
        start: Vec3::new(1.5, -2.25, 30.0),
        heading_deg: 90.0,
        radius_m: 250.0,
        length_m: 42.5,
        slope_start: 0.03,
        slope_end: -0.02,
        path_type: 2,
        width_m: 3.5,
        direction: 1,
        extra: Some(7),
        traffic_light_index: Some(4),
        approach_distance_m: Some(60.0),
        switch_position: Some(1),
    }
}

#[test]
fn a_path_copies_every_field_of_the_parser() {
    let p = full_path();
    let r = path_from_sco(&p);
    assert_eq!(r.start, [1.5, -2.25, 30.0]);
    assert_eq!(r.heading_deg, 90.0);
    assert_eq!(r.radius_m, 250.0);
    assert_eq!(r.length_m, 42.5);
    assert_eq!(r.slope_start, 0.03);
    assert_eq!(r.slope_end, -0.02);
    assert_eq!(r.path_type, 2);
    assert_eq!(r.width_m, 3.5);
    assert_eq!(r.direction, 1);
    assert_eq!(r.extra, Some(7));
    assert_eq!(r.traffic_light_index, Some(4));
    assert_eq!(r.approach_distance_m, Some(60.0));
    assert_eq!(r.switch_position, Some(1));
}

#[test]
fn a_path_rebuilds_the_parser_value_exactly() {
    let p = full_path();
    assert_eq!(parsed_path(&path_from_sco(&p)), p);
}

#[test]
fn a_path_without_options_rebuilds_without_options() {
    let p = ScoPath {
        extra: None,
        traffic_light_index: None,
        approach_distance_m: None,
        switch_position: None,
        ..full_path()
    };
    let r = path_from_sco(&p);
    assert!(r.extra.is_none() && r.traffic_light_index.is_none());
    assert!(r.approach_distance_m.is_none() && r.switch_position.is_none());
    assert_eq!(parsed_path(&r), p);
}

#[test]
fn a_spline_arm_copies_every_field_and_rebuilds_exactly() {
    let h = ScoSplineHelper {
        profile_file: "junction.sli".into(),
        position: Vec3::new(-4.0, 0.5, 12.0),
        rotation_deg: 15.0,
        extra: vec![1.0, 2.5],
    };
    let r = helper_from_sco(&h);
    assert_eq!(r.profile_file, "junction.sli");
    assert_eq!(r.position, [-4.0, 0.5, 12.0]);
    assert_eq!(r.rotation_deg, 15.0);
    assert_eq!(r.extra, vec![1.0, 2.5]);
    assert_eq!(parsed_helper(&r), h);
}

#[test]
fn a_scenery_object_yields_its_paths_and_arms_in_order() {
    let mut sco = SceneryObject::default();
    sco.paths.push(full_path());
    sco.paths.push(ScoPath {
        start: Vec3::ZERO,
        ..full_path()
    });
    sco.spline_helpers.push(ScoSplineHelper {
        profile_file: "a.sli".into(),
        position: Vec3::X,
        rotation_deg: 0.0,
        extra: Vec::new(),
    });
    let r = scenery_from_object(&sco);
    assert_eq!(r.paths.len(), 2);
    assert_eq!(r.paths[0], path_from_sco(&sco.paths[0]));
    assert_eq!(r.paths[1].start, [0.0, 0.0, 0.0]);
    assert_eq!(
        r.spline_helpers,
        vec![helper_from_sco(&sco.spline_helpers[0])]
    );
    assert_eq!(r.spline_helpers[0].profile_file, "a.sli");
    assert_eq!(r.spline_helpers[0].position, [1.0, 0.0, 0.0]);
}
