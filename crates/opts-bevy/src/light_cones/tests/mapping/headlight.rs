//! Headlight and spotlight cones, and the ground clip height of a cone.

use super::*;
use opts_model::model_cfg::{LightEffectRecord, SpotlightRecord};

/// A headlight record pointing along `direction`, at the fixture position of `light()`.
fn headlight(direction: Vec3, inner: f32, outer: f32) -> LightEffectRecord {
    LightEffectRecord {
        position: [1.0, 2.0, 7.0],
        direction: direction.to_array(),
        color: [255.0, 128.0, 0.0],
        size_m: 1.0,
        variable: "NightlightA".into(),
        factor: 1.0,
        omni: false,
        cone_inner_deg: inner,
        cone_outer_deg: outer,
        time_const_s: 0.0,
        volumetric_cone: false,
        bitmap: String::new(),
        after_mesh: None,
        lod_threshold: None,
    }
}

#[test]
fn a_headlight_cone_follows_the_light_and_a_spotlight_cone_its_range() {
    // OMSI forward (+y) is Bevy -Z.
    let h = headlight(Vec3::Y, 150.0, 190.0);
    let s = headlight_cone_shape(&h).expect("headlight");
    assert!((s.dir - Vec3::NEG_Z).length() < 1e-6);
    assert_eq!(s.length, HEADLIGHT_CONE_LENGTH_M);
    assert!(
        (s.half_angle - HEADLIGHT_CORONA_BEAM_HALF_DEG.to_radians()).abs() < 1e-6,
        "an outer angle of 190 degrees is a corona angle: a narrow beam"
    );
    let beam = headlight_cone_shape(&headlight(Vec3::Y, 20.0, 40.0)).expect("beam");
    assert!(
        (beam.half_angle - 20f32.to_radians()).abs() < 1e-6,
        "a real beam angle is kept"
    );
    assert!(headlight_cone_shape(&headlight(Vec3::ZERO, 1.0, 2.0)).is_none());

    let spot = SpotlightRecord {
        pos: [0.5, 3.0, 0.7],
        dir: [0.0, 1.0, 0.0],
        color_rgb: [255, 245, 215],
        range: 500.0,
        inner_cone: 30.0,
        outer_cone: 70.0,
    };
    let c = spotlight_cone_shape(&spot);
    // In the SpotLight entity's frame: apex at the origin, along -Z, range capped at 40 m.
    assert_eq!((c.apex, c.dir), (Vec3::ZERO, Vec3::NEG_Z));
    assert_eq!(c.length, SPOT_CONE_MAX_LENGTH_M);
    assert!(
        (c.half_angle - HEADLIGHT_CORONA_BEAM_HALF_DEG.to_radians()).abs() < 1e-6,
        "35 degrees clamped to the haze limit"
    );
    let near = SpotlightRecord {
        range: 12.0,
        ..spot
    };
    assert_eq!(spotlight_cone_shape(&near).length, 12.0);
    assert_eq!(c.transform().rotation, Quat::IDENTITY);
}
#[test]
fn the_ground_clip_height_follows_the_apex() {
    let down = Vec3::new(0.0, 0.0, -1.0);
    let s = lantern_cone_shape(&light(down, false, true, 120.0, 200.0)).expect("cone");
    assert_eq!(s.ground_h, Some(7.0));
    let h = headlight_cone_shape(&headlight(Vec3::Y, 50.0, 190.0)).expect("head");
    assert_eq!(h.ground_h, Some(7.0), "the fixture's z is 7 m");
    let mut low = headlight(Vec3::Y, 50.0, 190.0);
    low.position = [0.5, 1.9, 0.1];
    assert_eq!(headlight_cone_shape(&low).unwrap().ground_h, None);
    let spot = SpotlightRecord {
        pos: [0.5, 3.0, 0.7],
        dir: [0.0, 1.0, 0.0],
        color_rgb: [255; 3],
        range: 100.0,
        inner_cone: 30.0,
        outer_cone: 70.0,
    };
    assert_eq!(spotlight_cone_shape(&spot).ground_h, Some(0.7));
}
