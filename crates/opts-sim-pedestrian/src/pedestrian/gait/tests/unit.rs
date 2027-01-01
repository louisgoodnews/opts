//! Unit tests of `opts-sim-pedestrian/src/pedestrian/gait.rs`.

use super::*;

fn walk() -> WalkParamsRecord {
    WalkParamsRecord {
        stride_m: 1.4,
        upper_arm_beta_deg: 70.0,
        arm_swing: 0.7,
        hip_sway: 1.0,
        waist_sway: 0.0,
    }
}

#[test]
fn legs_and_arms_alternate() {
    let g = gait(&walk(), 0.9, 1.0);
    assert!((g.thigh[0] + g.thigh[1]).abs() < 1e-6);
    assert!((g.arm[0] + g.arm[1]).abs() < 1e-6);
    // Left arm swings against the left leg.
    assert!(g.thigh[0] * g.arm[0] < 0.0);
}

#[test]
fn step_length_matches_the_stride() {
    let a = thigh_amplitude(1.4, 0.9);
    // Heel-to-heel distance of the extreme positions is one step = half the stride.
    let step = 2.0 * 0.9 * a.sin();
    assert!((step - 0.7).abs() < 1e-4);
}

#[test]
fn one_cycle_is_periodic() {
    let a = gait(&walk(), 0.9, 0.7);
    let b = gait(&walk(), 0.9, 0.7 + std::f32::consts::TAU);
    assert!((a.thigh[0] - b.thigh[0]).abs() < 1e-4);
    assert!((a.knee[1] - b.knee[1]).abs() < 1e-4);
}

#[test]
fn knees_never_hyperextend() {
    for k in 0..100 {
        let g = gait(&walk(), 0.9, k as f32 * 0.1);
        assert!(g.knee.iter().all(|x| *x >= 0.0 && *x <= 1.0));
        assert!(g.bob >= 0.0);
    }
}
