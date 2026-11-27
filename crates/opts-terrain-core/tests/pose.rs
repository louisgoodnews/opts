//! Centreline pose tests: a straight spline climbs, a right turn ends south of its start, and the
//! height offset of a plain and of a `[spline_h]` spline.

use glam::Vec3;
use opts_core::formats::map::MapSplineInstance;
use opts_terrain_core::{height_offset, spline_pose};

fn straight() -> MapSplineInstance {
    MapSplineInstance {
        flag: 0,
        sli_file: String::new(),
        id_code: 1,
        conn_id_1: 0,
        conn_id_2: 0,
        position: Vec3::new(10.0, 20.0, 5.0),
        heading_deg: 90.0,
        length_m: 100.0,
        radius_m: 0.0,
        gradient_start: 0.02,
        gradient_end: 0.02,
        has_height_profile: false,
        mirrored: false,
        raw_params: vec![],
    }
}

#[test]
fn straight_pose_heads_east_and_climbs() {
    let p = spline_pose(&straight(), 50.0);
    assert!((p.x - 60.0).abs() < 1e-3 && (p.y - 20.0).abs() < 1e-3);
    assert!((p.z - 6.0).abs() < 1e-4);
}

#[test]
fn right_turn_arc_ends_south_of_east_start() {
    let mut inst = straight();
    inst.radius_m = 100.0;
    inst.length_m = 200.0;
    let p = spline_pose(&inst, 100.0 * std::f32::consts::FRAC_PI_2);
    // Heading east, turning right by 90° ends heading south, 100 m east and 100 m south.
    assert!((p.x - 110.0).abs() < 0.05 && (p.y - -80.0).abs() < 0.05);
}

fn inst(heading: f32, radius: f32) -> MapSplineInstance {
    MapSplineInstance {
        flag: 0,
        sli_file: String::new(),
        id_code: 1,
        conn_id_1: 0,
        conn_id_2: 0,
        position: Vec3::new(10.0, 20.0, 5.0),
        heading_deg: heading,
        length_m: 40.0,
        radius_m: radius,
        gradient_start: 0.0,
        gradient_end: 0.0,
        has_height_profile: false,
        mirrored: false,
        raw_params: Vec::new(),
    }
}

#[test]
fn plain_spline_rises_by_the_average_of_its_percent_gradients() {
    let mut inst = inst(0.0, 0.0);
    inst.length_m = 30.2;
    inst.gradient_start = 0.07;
    inst.gradient_end = 0.06;
    let z = height_offset(&inst, 30.2, 30.2);
    assert!((z - 1.963).abs() < 1e-3, "{z}");
}

#[test]
fn spline_h_reaches_its_explicit_height_with_a_smooth_ramp() {
    let mut inst = inst(0.0, 0.0);
    inst.length_m = 10.0;
    inst.has_height_profile = true;
    inst.raw_params = vec!["0".into(), "0".into(), "0.5".into()];
    assert!((height_offset(&inst, 10.0, 10.0) - 0.5).abs() < 1e-6);
    assert!(
        (height_offset(&inst, 5.0, 10.0) - 0.25).abs() < 1e-6,
        "S-curve midpoint"
    );
    assert!(height_offset(&inst, 1.0, 10.0) < 0.05, "starts flat");
}
