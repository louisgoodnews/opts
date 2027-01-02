//! Unit tests for `super` (`brake.rs`).

use super::*;
use crate::first_bus;

const PEAK: f64 = 1_200.0;

fn split(accelerator: f64, pedal: f64, available: f64) -> BrakeSplit {
    first_bus().brake.split(accelerator, pedal, PEAK, available)
}

#[test]
fn releasing_the_accelerator_brakes_lightly_with_the_motor_only() {
    let s = split(0.0, 0.0, PEAK);
    assert_eq!(s.motor_torque, 0.15 * PEAK);
    assert_eq!(s.friction_torque, 0.0);
    assert_eq!(s.motor_demand, 0.15);
    assert_eq!(split(0.0, 0.0, 0.0), BrakeSplit::default());
}

#[test]
fn a_pressed_accelerator_does_not_brake() {
    assert_eq!(split(0.1, 0.0, PEAK), BrakeSplit::default());
}

#[test]
fn the_motor_brakes_first_and_friction_fills_the_rest() {
    let light = split(0.0, 0.2, PEAK);
    assert_eq!((light.motor_torque, light.friction_torque), (900.0, 0.0));
    let hard = split(0.0, 1.0, PEAK);
    assert_eq!(hard.motor_torque, PEAK);
    assert_eq!(hard.friction_torque, 4_500.0 - PEAK);
}

#[test]
fn the_same_pedal_gives_the_same_sum_whatever_is_available() {
    for available in [0.0, 100.0, 700.0, PEAK] {
        let s = split(0.0, 0.5, available);
        assert_eq!(s.motor_torque + s.friction_torque, 2_250.0);
        assert!(s.motor_torque <= available);
    }
}
