//! Unit tests of `opts-sim/src/vehicle/ground.rs`.

use super::*;

fn probe(heading: f32) -> GroundProbe {
    GroundProbe {
        origin: Vec2::new(10.0, 20.0),
        heading,
        rear_y: -6.0,
        front_y: 1.0,
        track_m: 2.0,
    }
}

#[test]
fn flat_ground_gives_zero_pitch_and_roll() {
    let g = GroundSample::from_heights(probe(0.7), [3.0; 4]).goal();
    assert!(g.pitch.abs() < 1e-6 && g.roll.abs() < 1e-6);
    assert!((g.elevation - 3.0).abs() < 1e-6);
}

#[test]
fn a_constant_slope_gives_the_slope_angle_and_the_joint_difference() {
    // 10 % grade along the heading: pitch is atan(0.1) for every unit, so β is 0; a unit
    // on a different grade gives β = difference of the two angles.
    let p = probe(0.0);
    let [r, f] = [-6.0_f32, 1.0];
    let up = |slope: f32| {
        GroundSample::from_heights(p, [r * slope, r * slope, f * slope, f * slope]).goal()
    };
    let a = up(0.1);
    assert!((a.pitch - 0.1_f32.atan()).abs() < 1e-5);
    let b = up(0.0);
    let beta = joint_beta_deg(a.pitch, b.pitch);
    assert!((beta - 0.1_f32.atan().to_degrees()).abs() < 1e-3);
    assert!(joint_beta_deg(a.pitch, a.pitch).abs() < 1e-6);
}

#[test]
fn a_cross_slope_gives_positive_roll_when_the_right_side_is_up() {
    let g = GroundSample::from_heights(probe(0.0), [0.0, 0.2, 0.0, 0.2]).goal();
    assert!((g.roll - (0.1_f32).atan()).abs() < 1e-5, "{}", g.roll);
    // Facing east, "right" is south: the same heights read at a rotated probe still map
    // to the unit's own sides.
    let pts = probe(std::f32::consts::FRAC_PI_2).points();
    assert!((pts[1].y - pts[0].y + 2.0).abs() < 1e-4, "{pts:?}");
}

#[test]
fn the_filter_depends_on_the_step_only_through_dt() {
    let goal = UnitBody {
        elevation: 1.0,
        pitch: 0.2,
        roll: -0.1,
    };
    let mut a = UnitBody::default();
    let mut b = UnitBody::default();
    for _ in 0..64 {
        a.settle(goal, 1.0 / 64.0);
    }
    for _ in 0..128 {
        b.settle(goal, 1.0 / 128.0);
    }
    // Same time, different step: the first-order filter is exact for a constant goal.
    assert!((a.pitch - b.pitch).abs() < 1e-5 && (a.elevation - b.elevation).abs() < 1e-5);
    assert!(a.pitch > 0.19);
}
