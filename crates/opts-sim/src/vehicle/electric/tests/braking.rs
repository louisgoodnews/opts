//! Braking with the motor and the service brake, and the two driver aids.

use super::tests::{electric_bus, run, DT};
use crate::surface_grip::MU_SNOW;
use crate::vehicle::inputs::GearPosition;
use crate::vehicle::VehicleSimulation;
use opts_sim_powertrain::DriveOutputs;

fn rolling(level: f32, speed_m_s: f32) -> VehicleSimulation {
    let mut sim = electric_bus(level);
    sim.chassis.local_velocity.y = speed_m_s;
    sim
}

fn outputs(sim: &VehicleSimulation) -> DriveOutputs {
    *sim.electric.as_ref().unwrap().outputs().unwrap()
}

/// The risk of slice 2: the cut at zero throttle removes the scripts' braking torque. The motor
/// must brake with the accelerator released, and the energy must reach the battery.
#[test]
fn a_released_accelerator_brakes_with_the_motor() {
    let after = |gear| {
        let mut sim = rolling(0.5, 10.0);
        sim.inputs.set_gear(gear);
        run(&mut sim, 2.0);
        sim
    };
    let (released, coasting) = (after(GearPosition::Drive), after(GearPosition::Neutral));
    let speed = |s: &VehicleSimulation| s.chassis.forward_speed_m_s();
    let deceleration = (speed(&coasting) - speed(&released)) / 2.0;
    // 15 % of 1200 Nm through 10:1 on 0.49 m against 18 t is 0.21 m/s^2.
    assert!((0.17..0.25).contains(&deceleration), "{deceleration} m/s^2");
    let out = outputs(&released);
    assert!(out.motor_torque < -150.0 && out.battery_current < 0.0);
    assert!(released.fuel_level().unwrap() > 0.5);
    assert_eq!(released.brakes.pressure, 0.0, "the motor brakes alone");
}

/// Backwards the motor brakes too, and neither direction ends in a roll the other way.
#[test]
fn braking_ends_at_standstill_in_both_directions() {
    for start in [8.0, -8.0] {
        let mut sim = rolling(0.5, start);
        sim.inputs.set_service_brake(0.4);
        for _ in 0..(15.0 / DT) as usize {
            sim.step(DT);
            let v = sim.chassis.forward_speed_m_s();
            assert!(v * start >= 0.0, "pushed to {v} m/s from {start} m/s");
        }
        assert_eq!(sim.chassis.forward_speed_m_s(), 0.0);
    }
}

/// Mean deceleration from 45 to 10 km/h after braking from 50 km/h, and the largest brake pressure.
fn pedal_deceleration(level: f32, pedal: f32) -> (f32, f32) {
    let mut sim = rolling(level, 50.0 / 3.6);
    sim.inputs.set_service_brake(pedal);
    let (mut seconds, mut pressure) = (0.0, 0.0_f32);
    while sim.chassis.forward_speed_m_s() > 10.0 / 3.6 {
        if sim.chassis.forward_speed_m_s() < 45.0 / 3.6 {
            seconds += DT;
            pressure = pressure.max(sim.brakes.pressure);
        }
        sim.step(DT);
    }
    (35.0 / 3.6 / seconds, pressure)
}

/// Acceptance of slice 2: the same pedal decelerates the same within 5 % whatever the battery
/// takes; the service brake fills what a full battery refuses.
#[test]
fn the_pedal_brakes_the_same_with_a_full_and_a_half_full_battery() {
    for pedal in [0.15, 0.4, 0.8] {
        let ((full, full_pressure), (half, half_pressure)) = (
            pedal_deceleration(1.0, pedal),
            pedal_deceleration(0.5, pedal),
        );
        assert!((full / half - 1.0).abs() < 0.05, "{pedal}: {full} {half}");
        assert!(full_pressure > half_pressure, "{pedal}");
    }
    assert!(pedal_deceleration(0.5, 0.15).1 < 0.01, "the motor first");
}

/// In neutral the motor is off, and the service brake carries the whole pedal.
#[test]
fn neutral_leaves_the_pedal_to_the_service_brake() {
    let mut sim = rolling(0.5, 10.0);
    sim.inputs.set_gear(GearPosition::Neutral);
    sim.inputs.set_service_brake(0.4);
    run(&mut sim, 1.0);
    assert_eq!(outputs(&sim).motor_torque, 0.0);
    assert!(sim.brakes.pressure > 0.1);
}

/// ABS stops the regeneration, and keeps the wheels turning on snow.
#[test]
fn abs_switches_the_motor_brake_off() {
    let worst_slip = |abs: bool| {
        let mut sim = rolling(0.5, 12.0);
        sim.road_friction = MU_SNOW;
        sim.driver_aids.abs = abs;
        sim.inputs.set_service_brake(0.8);
        let (mut worst, mut locked_out) = (0.0_f32, false);
        for n in 0..128 {
            let acted = sim.driver_aids.abs_acts();
            sim.step(DT);
            if acted {
                locked_out = true;
                assert_eq!(outputs(&sim).motor_torque, 0.0);
                assert_eq!(outputs(&sim).regeneration_available, 0.0);
            }
            let w = sim.axles[1].left_wheel;
            let v = sim.chassis.forward_speed_m_s();
            if n > 64 {
                worst = worst.min(w.angular_velocity_rad_s * w.rolling_radius_m / v - 1.0);
            }
        }
        (worst, locked_out)
    };
    let ((with, acted), (without, never)) = (worst_slip(true), worst_slip(false));
    assert!(acted && !never);
    assert!(without < -0.9, "without ABS the wheels lock: {without}");
    assert!(with > -0.9, "with ABS they turn: {with}");
}

/// ASR lowers the torque before the drive step: less slip, and the battery pays for less. It
/// works in reverse as well.
#[test]
fn asr_saves_slip_and_battery_power() {
    let run_on_snow = |asr: bool, gear| {
        let mut sim = electric_bus(0.6);
        sim.road_friction = 0.1;
        sim.driver_aids.asr = asr;
        sim.inputs.set_gear(gear);
        sim.inputs.set_throttle(1.0);
        run(&mut sim, 2.0);
        (outputs(&sim), sim.driver_aids.drive_share)
    };
    for gear in [GearPosition::Drive, GearPosition::Reverse] {
        let ((with, share), (without, full)) = (run_on_snow(true, gear), run_on_snow(false, gear));
        assert!(share < 1.0 && full == 1.0, "{gear:?}");
        assert!(with.battery_power < 0.7 * without.battery_power, "{gear:?}");
    }
}

/// The rotor turns with the wheels: the same torque spins them up more slowly.
#[test]
fn the_rotor_inertia_slows_the_wheels() {
    use crate::vehicle::axle::WheelState;
    use crate::vehicle::wheels::{step_geared_wheel, step_wheel, WheelTorques};
    let (mut alone, mut geared) = (WheelState::default(), WheelState::default());
    step_wheel(&mut alone, 1_000.0, 0.0, 0.0, 0.0, 0.85, DT);
    let torques = WheelTorques {
        drive_nm: 1_000.0,
        brake_nm: 0.0,
        geared_inertia_kg_m2: 25.0,
    };
    step_geared_wheel(&mut geared, torques, 0.0, 0.0, 0.85, DT);
    let inertia = 90.0 * 0.49 * 0.49;
    let ratio = geared.angular_velocity_rad_s / alone.angular_velocity_rad_s;
    assert!((ratio - inertia / (inertia + 25.0)).abs() < 1e-4, "{ratio}");
}
