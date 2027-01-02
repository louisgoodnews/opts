//! Unit tests for `super` (`step.rs`): helpers and the behaviour of single situations.

use super::*;
use crate::{first_bus, ActiveLimit, ConsumptionMode};

pub(super) const DT: f64 = 1.0 / 64.0;

pub(super) fn bus() -> CheckedSpec {
    first_bus().check().expect("valid data")
}

/// Asserts both balances of decision 0102 within 1e-6 of the power turned over.
pub(super) fn assert_balances(o: &DriveOutputs) {
    let used = [
        o.mechanical_power,
        o.copper_loss,
        o.iron_loss,
        o.inverter_loss,
        o.auxiliary_power,
        o.resistor_power,
    ];
    let link = o.battery_power + o.generator_power - used.iter().sum::<f64>();
    let turned = o.battery_power.abs() + used.iter().map(|p| p.abs()).sum::<f64>();
    assert!(link.abs() <= 1e-6 * turned, "DC link {link} W: {o:?}");
    let source = o.open_circuit_voltage * o.battery_current;
    let inside = o.battery_loss + o.polarisation_voltage * o.battery_current;
    let battery = source - o.battery_power - inside;
    assert!(
        battery.abs() <= 1e-6 * source.abs(),
        "battery {battery} W: {o:?}"
    );
}

/// Holds `inputs` for a second from `charge` and returns the state and the last outputs.
pub(super) fn hold(charge: f64, inputs: DriveInputs) -> (DriveState, DriveOutputs) {
    let spec = bus();
    let mut state = DriveState::new(&spec, charge);
    let mut last = step(&spec, &mut state, &inputs, DT);
    for _ in 0..63 {
        last = step(&spec, &mut state, &inputs, DT);
        assert_balances(&last);
    }
    (state, last)
}

fn driving(demand: f64, motor_speed: f64) -> DriveInputs {
    DriveInputs {
        demand,
        motor_speed,
        auxiliary_load: 8_000.0,
        ..DriveInputs::default()
    }
}

fn braking(motor_speed: f64) -> DriveInputs {
    DriveInputs {
        braking: true,
        ..driving(1.0, motor_speed)
    }
}

#[test]
fn torque_follows_the_demand_with_the_lag() {
    let spec = bus();
    let mut state = DriveState::new(&spec, 0.6);
    let first = step(&spec, &mut state, &driving(0.5, 50.0), DT);
    let expected = 600.0 * DT / (0.05 + DT);
    assert!((first.motor_torque - expected).abs() < 1e-9);
    let (_, last) = hold(0.6, driving(0.5, 50.0));
    assert!((last.motor_torque - 600.0).abs() < 1e-3);
    assert!((last.wheel_torque - 5_760.0).abs() < 1e-2);
    assert_eq!(last.limit, ActiveLimit::None);
}

#[test]
fn forward_and_reverse_are_mirror_images() {
    for (demand, speed) in [(1.0, 20.0), (1.0, 250.0), (0.3, -60.0), (0.0, 100.0)] {
        for inputs in [driving(demand, speed), braking(speed)] {
            let mirrored = DriveInputs {
                demand: -inputs.demand,
                motor_speed: -inputs.motor_speed,
                ..inputs
            };
            let (a, out) = hold(0.6, inputs);
            let (b, mirror) = hold(0.6, mirrored);
            assert_eq!(a.charge, b.charge);
            assert_eq!(a.torque, -b.torque);
            assert_eq!(out.battery_power, mirror.battery_power);
        }
    }
}

#[test]
fn standstill_gives_no_brake_torque_but_full_drive_torque() {
    let (_, out) = hold(0.6, braking(0.0));
    assert_eq!((out.motor_torque, out.regeneration_available), (0.0, 0.0));
    let (_, out) = hold(0.6, driving(1.0, 0.0));
    assert!((out.motor_torque - 1_200.0).abs() < 1e-2);
}

#[test]
fn a_roll_back_is_caught_with_the_full_torque() {
    // Demand forwards, slow motion backwards: not a brake demand, so nothing fades.
    let (_, out) = hold(0.6, driving(1.0, -0.5));
    assert!((out.motor_torque - 1_200.0).abs() < 1e-2);
}

#[test]
fn braking_never_acts_in_the_direction_of_motion() {
    let spec = bus();
    let mut state = DriveState::new(&spec, 0.6);
    for _ in 0..64 {
        let _ = step(&spec, &mut state, &driving(1.0, 5.0), DT);
    }
    for speed in [5.0, 1.0, 0.0, -0.1, 0.1] {
        let out = step(&spec, &mut state, &braking(speed), DT);
        assert!(out.motor_torque * speed <= 0.0, "{out:?}");
        assert!(speed != 0.0 || out.motor_torque == 0.0);
    }
}

#[test]
fn extreme_inputs_give_finite_numbers() {
    let extremes = [0.0, 1e-300, 1e300, -1e300, f64::NAN, f64::INFINITY];
    let spec = bus();
    for demand in extremes {
        for motor_speed in extremes {
            for load in extremes {
                for (braking, dt) in [(false, DT), (true, DT), (false, load), (true, 0.0)] {
                    let inputs = DriveInputs {
                        demand,
                        braking,
                        motor_speed,
                        traction_share: demand,
                        auxiliary_load: load,
                        generator_power: demand,
                        mode: ConsumptionMode::Accelerated,
                        ..DriveInputs::default()
                    };
                    let mut state = DriveState::new(&spec, 0.5);
                    let out = step(&spec, &mut state, &inputs, dt);
                    assert!(!format!("{out:?}{state:?}").contains("NaN"), "{inputs:?}");
                    assert!(out.motor_torque.is_finite() && out.battery_power.is_finite());
                    assert!((0.0..=1.0).contains(&state.charge));
                }
            }
        }
    }
}
