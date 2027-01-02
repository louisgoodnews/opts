//! Unit tests for `super` (`motor.rs`).

use crate::{first_bus, InverterSpec};

/// Largest torque of the first bus's motor at `speed` (rad/s) and `voltage`.
fn torque_at(speed: f64, voltage: f64) -> f64 {
    let spec = first_bus();
    let flux = InverterSpec::flux_limit(voltage, speed * 4.0);
    spec.motor
        .max_torque_current(spec.inverter.max_current, flux)
        .map_or(0.0, |iq| iq * spec.motor.torque_constant())
}

#[test]
fn torque_is_constant_below_the_corner_speed_and_falls_above() {
    // 677 V give a corner speed of about 1,460 rpm (153 rad/s).
    assert_eq!(torque_at(0.0, 677.0), 1_200.0);
    assert_eq!(torque_at(150.0, 677.0), 1_200.0);
    let mut last = 1_200.0;
    for speed in [160.0, 200.0, 250.0, 300.0, 400.0] {
        let torque = torque_at(speed, 677.0);
        assert!(torque < last && torque > 0.0, "{speed}: {torque}");
        last = torque;
    }
}

#[test]
fn a_lower_voltage_lowers_the_corner_speed() {
    assert_eq!(torque_at(130.0, 677.0), 1_200.0);
    assert!(torque_at(130.0, 540.0) < 1_200.0);
    assert!(torque_at(250.0, 540.0) < torque_at(250.0, 677.0));
}

#[test]
fn limit_currents_lie_within_both_circles() {
    let spec = first_bus();
    for speed in [0.0, 100.0, 153.0, 200.0, 400.0, 700.0] {
        let flux = InverterSpec::flux_limit(677.0, speed * 4.0);
        let Some(iq) = spec.motor.max_torque_current(400.0, flux) else {
            continue;
        };
        let c = spec.motor.currents(iq * spec.motor.torque_constant(), flux);
        assert!(c.magnitude() <= 400.0 + 1e-6, "{speed}: {c:?}");
        let d = spec.motor.inductance * c.field + spec.motor.flux_linkage;
        let q = spec.motor.inductance * c.torque;
        assert!((d * d + q * q).sqrt() <= flux * (1.0 + 1e-9), "{speed}");
    }
}

#[test]
fn voltage_limit_alone_applies_when_the_current_can_cancel_the_magnets() {
    // psi / L is 500 A, so 600 A reach the centre of the voltage circle.
    let motor = first_bus().motor;
    assert_eq!(motor.max_torque_current(600.0, 0.1), Some(0.1 / 1.0e-3));
}

#[test]
fn a_motor_that_is_too_fast_cannot_be_controlled() {
    // 400 A weaken the field to 0.1 Vs at most.
    let motor = first_bus().motor;
    assert!(motor.max_torque_current(400.0, 0.11).is_some());
    assert_eq!(motor.max_torque_current(400.0, 0.09), None);
}
