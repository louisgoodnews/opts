//! Unit tests of `opts-sim/src/lane_assist.rs`.

use super::*;

#[test]
fn defaults_off_and_gates_on_min_speed() {
    let mut assist = LaneAssist::new();
    assert!(!assist.is_enabled());
    assert_eq!(assist.evaluate(1.0, 40.0 / 3.6, 0.3), LaneHint::Off);

    assert!(assist.toggle());
    assert_eq!(
        assist.evaluate(1.0, 19.9 / 3.6, 0.3),
        LaneHint::BelowMinSpeed
    );
    assert!(!assist.toggle());
    assert_eq!(assist.evaluate(1.0, 40.0 / 3.6, 0.3), LaneHint::Off);
}

#[test]
fn reports_centered_or_drift_side_without_steering() {
    let mut assist = LaneAssist::new();
    assist.toggle();
    let speed = 50.0 / 3.6;
    assert_eq!(assist.evaluate(0.25, speed, 0.3), LaneHint::Centered);
    assert_eq!(assist.evaluate(-0.3, speed, 0.3), LaneHint::Centered);
    assert_eq!(assist.evaluate(0.45, speed, 0.3), LaneHint::DriftLeft(0.45));
    assert_eq!(assist.evaluate(-0.5, speed, 0.3), LaneHint::DriftRight(0.5));
}

#[test]
fn threshold_from_lane_width_computes_half_clearance() {
    let t = LaneAssist::threshold_from_lane_width(3.25, 2.55);
    assert!((t - 0.35).abs() < 1e-5, "got {t}");
    assert_eq!(LaneAssist::threshold_from_lane_width(2.4, 2.55), 0.0);
}
