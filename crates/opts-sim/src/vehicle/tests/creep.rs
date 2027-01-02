//! A script-driven bus at zero throttle does not creep (OPTS-151): on flat ground it stays at
//! rest, and a set parking brake holds it against the scripted torque.

use super::*;

/// A standing bus on flat ground with the scripts pushing `torque_nm` at the wheels.
fn scripted_bus(torque_nm: f32, gear: GearPosition, throttle: f32) -> VehicleSimulation {
    let mut sim = VehicleSimulation::new_standard_bus(11_500.0, 5.85);
    sim.inputs.set_parking_brake(false);
    sim.inputs.set_gear(gear);
    sim.inputs.set_throttle(throttle);
    sim.script_drive = Some(ScriptDrive {
        wheel_torque_nm: torque_nm,
        brake_force_n: 0.0,
    });
    sim
}

/// Steps the bus for 18 seconds at 64 Hz.
fn run_18s(sim: &mut VehicleSimulation) {
    for _ in 0..(18 * 64) {
        sim.step(1.0 / 64.0);
    }
}

#[test]
fn a_scripted_bus_with_the_throttle_at_zero_stays_at_rest_in_drive() {
    let mut sim = scripted_bus(800.0, GearPosition::Drive, 0.0);
    run_18s(&mut sim);
    assert!(sim.chassis.forward_speed_m_s().abs() < 0.01);
}

#[test]
fn a_scripted_bus_with_the_throttle_at_zero_stays_at_rest_in_neutral() {
    let mut sim = scripted_bus(800.0, GearPosition::Neutral, 0.0);
    run_18s(&mut sim);
    assert!(sim.chassis.forward_speed_m_s().abs() < 0.01);
}

#[test]
fn a_set_parking_brake_holds_a_scripted_bus_against_the_torque() {
    let mut sim = scripted_bus(800.0, GearPosition::Drive, 0.3);
    sim.inputs.set_parking_brake(true);
    run_18s(&mut sim);
    assert!(sim.chassis.forward_speed_m_s().abs() < 0.01);
}

/// Steps a standing bus on a plane of grade `slope` for `seconds`, with the ground re-sampled
/// every step.
fn run_on_slope(sim: &mut VehicleSimulation, slope: f32, seconds: f32) {
    let dt = 1.0 / 64.0;
    for _ in 0..(seconds * 64.0) as usize {
        sim.apply_ground(&samples_on_slope(sim, slope), dt);
        sim.step(dt);
    }
}

#[test]
fn a_bus_with_no_brake_rolls_on_a_slope_at_zero_throttle() {
    let mut sim = scripted_bus(0.0, GearPosition::Neutral, 0.0);
    run_on_slope(&mut sim, 0.1, 5.0);
    assert!(sim.chassis.forward_speed_m_s().abs() > 0.5);
}

#[test]
fn a_set_parking_brake_holds_a_bus_on_a_slope() {
    let mut sim = scripted_bus(0.0, GearPosition::Neutral, 0.0);
    sim.inputs.set_parking_brake(true);
    run_on_slope(&mut sim, 0.1, 5.0);
    assert!(sim.chassis.forward_speed_m_s().abs() < 0.01);
}

/// Speed after 2 s from 10 m/s at zero throttle with `torque_nm` from the scripts.
fn speed_after_releasing(torque_nm: f32) -> f32 {
    let mut sim = scripted_bus(torque_nm, GearPosition::Drive, 0.0);
    sim.chassis.local_velocity.y = 10.0;
    for _ in 0..(2 * 64) {
        sim.step(1.0 / 64.0);
    }
    sim.chassis.forward_speed_m_s()
}

/// Pins today's behaviour of the scripts' drive, which slice 2 of the electric drive must not
/// change (decision 0102, answer 7): the cut removes a braking torque as well (OPTS-364). The
/// electric drive has its own path, see `electric/tests/unit.rs`.
#[test]
fn the_zero_throttle_cut_also_removes_negative_script_torque() {
    assert_eq!(speed_after_releasing(-6000.0), speed_after_releasing(0.0));
}
