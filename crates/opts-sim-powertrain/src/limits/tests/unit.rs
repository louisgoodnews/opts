//! Unit tests for `super` (`limits.rs`), with a simple power curve: `-50 t + 0.5 t^2 + 100`, lowest at 50.

use super::*;

fn braking(t: f64) -> f64 {
    -50.0 * t + 0.5 * t * t + 100.0
}

const WIDE: PowerWindow = PowerWindow {
    min: -1.0e9,
    max: 1.0e9,
};

#[test]
fn brake_torque_stops_at_the_lowest_power() {
    let most = most_braking(braking, 200.0, WIDE);
    assert!((most.torque - 50.0).abs() < 1e-4, "{most:?}");
    assert_eq!(most.limit, ActiveLimit::Regeneration);
}

#[test]
fn brake_torque_reaches_a_cap_below_the_lowest_power() {
    let most = most_braking(braking, 30.0, WIDE);
    assert_eq!(most.torque, 30.0);
    assert_eq!(most.limit, ActiveLimit::None);
}

#[test]
fn brake_torque_stops_at_the_charging_limit() {
    let window = PowerWindow {
        min: -500.0,
        max: 1.0e9,
    };
    let most = most_braking(braking, 200.0, window);
    assert!((braking(most.torque) + 500.0).abs() < 1e-6, "{most:?}");
    assert!(most.torque < 50.0);
    assert_eq!(most.limit, ActiveLimit::BatteryCharge);
}

#[test]
fn drive_torque_stops_at_the_discharging_limit() {
    let window = PowerWindow {
        min: 0.0,
        max: 1_000.0,
    };
    let driving = |t: f64| 50.0 * t + 0.5 * t * t + 100.0;
    let limited = allowed(driving, 100.0, false, window);
    assert!((driving(limited.torque) - 1_000.0).abs() < 1e-6);
    assert!(driving(limited.torque) <= 1_000.0);
    assert_eq!(limited.limit, ActiveLimit::BatteryDischarge);
    let free = allowed(driving, 5.0, false, window);
    assert_eq!((free.torque, free.limit), (5.0, ActiveLimit::None));
}

#[test]
fn torque_against_a_roll_back_passes_the_lowest_power() {
    let limited = allowed(braking, 120.0, true, WIDE);
    assert_eq!((limited.torque, limited.limit), (120.0, ActiveLimit::None));
}
