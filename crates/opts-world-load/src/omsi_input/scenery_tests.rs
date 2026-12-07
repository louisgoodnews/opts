//! The record-based scenery input equals the parser-based one, field by field (S9e).

use glam::Vec3;
use opts_core::formats::scenery::{
    SceneryObject, ScoPath, ScoPhase, ScoSplineHelper, ScoTrafficLightGroup, ScoTrafficLightProgram,
};
use opts_importer::scenery::scenery_from_object;

use super::{scenery_input, scenery_input_from_record};

/// A parsed object with a lane, a light group and an absolute-height flag.
fn object(abs_height: bool, arms: usize) -> SceneryObject {
    SceneryObject {
        abs_height,
        bus_stop: true,
        paths: vec![ScoPath {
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
        }],
        spline_helpers: (0..arms)
            .map(|_| ScoSplineHelper {
                profile_file: "bridge.sli".to_string(),
                position: Vec3::ZERO,
                rotation_deg: 0.0,
                extra: Vec::new(),
            })
            .collect(),
        traffic_light_groups: vec![ScoTrafficLightGroup {
            cycle_time_sec: 99.99,
            programs: vec![ScoTrafficLightProgram {
                name: "Main".to_string(),
                phases: vec![ScoPhase {
                    state: 6,
                    duration_sec: 12.5,
                }],
                approach_distance_m: Some(50.0),
            }],
        }],
        ..SceneryObject::default()
    }
}

#[test]
fn the_record_input_equals_the_parser_input() {
    for (abs, arms) in [(false, 0), (true, 0), (false, 2)] {
        let sco = object(abs, arms);
        let rec = scenery_from_object(&sco);
        assert_eq!(scenery_input_from_record(&rec), scenery_input(&sco));
    }
}

#[test]
fn a_spline_arm_makes_the_record_absolute() {
    let rec = scenery_from_object(&object(false, 1));
    assert!(rec.has_absolute_height());
    assert!(scenery_input_from_record(&rec).absolute_height);
}

#[test]
fn the_abs_height_flag_is_copied_from_the_parser() {
    let rec = scenery_from_object(&object(true, 0));
    assert!(rec.abs_height);
    assert!(scenery_input_from_record(&rec).absolute_height);
    assert!(scenery_input_from_record(&rec).bus_stop);
}
