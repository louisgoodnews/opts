//! A drive cycle of an 18 t bus: driving, coasting, braking and standstill, then the way back in reverse.

use super::tests::{assert_balances, bus};
use super::*;
use crate::data::FIRST_BUS_AUXILIARY_LOAD;
use crate::ConsumptionMode;

/// Vehicle mass (kg) and wheel radius (m) of the first data set (OPTS assumptions).
const MASS: f64 = 18_000.0;
const RADIUS: f64 = 0.48;

/// What a run turned over.
struct Run {
    state: DriveState,
    drawn: f64,
    recovered: f64,
    top_speed: f64,
}

/// Demand and brake flag at `time` (s) of the 70 s cycle.
fn cycle(time: f64) -> (f64, bool) {
    match time {
        t if t < 15.0 => (1.0, false),
        t if t < 20.0 => (0.0, false),
        t if t < 40.0 => (0.4, true),
        t if t < 45.0 => (0.0, false),
        t if t < 55.0 => (-0.5, false),
        _ => (1.0, true),
    }
}

/// Runs the cycle `repeats` times with `rate` steps per second and checks every step.
fn run(rate: u32, repeats: u32, charge: f64, mode: ConsumptionMode) -> Run {
    let spec = bus();
    let dt = 1.0 / f64::from(rate);
    let gear = spec.get().gear.ratio;
    let inertia = MASS * RADIUS * RADIUS + spec.get().inertia_at_wheels();
    let mut state = DriveState::new(&spec, charge);
    let (mut wheel, mut drawn, mut recovered, mut top) = (0.0_f64, 0.0, 0.0, 0.0_f64);
    for index in 0..70 * rate * repeats {
        let (demand, braking) = cycle(f64::from(index % (70 * rate)) * dt);
        let inputs = DriveInputs {
            demand,
            braking,
            motor_speed: wheel * gear,
            auxiliary_load: FIRST_BUS_AUXILIARY_LOAD,
            mode,
            ..DriveInputs::default()
        };
        let out = step(&spec, &mut state, &inputs, dt);
        assert_balances(&out);
        assert!((0.1 - 1e-12..=0.95 + 1e-12).contains(&state.charge));
        assert!(out.battery_current <= 350.0 + 1e-6);
        assert!(out.battery_current >= -250.0 - 1e-6);
        assert!(out.motor_torque.abs() <= 1_200.0 + 1e-6);
        drawn += out.battery_power.max(0.0) * dt;
        recovered += (-out.battery_power).max(0.0) * dt;
        wheel += out.wheel_torque * dt / inertia;
        top = top.max(wheel * RADIUS);
    }
    Run {
        state,
        drawn,
        recovered,
        top_speed: top,
    }
}

#[test]
fn balances_and_limits_hold_at_every_step_of_the_cycle() {
    let result = run(64, 1, 0.6, ConsumptionMode::Realistic);
    // 50 km/h within the 15 s of full demand.
    assert!(result.top_speed > 13.9, "{}", result.top_speed);
    assert!(result.recovered > 0.3 * result.drawn);
    assert!(result.recovered < result.drawn);
}

#[test]
fn charge_follows_the_current_and_stays_in_its_window() {
    let near_full = run(64, 2, 0.95, ConsumptionMode::Accelerated);
    assert!(near_full.state.charge < 0.95);
    let to_empty = run(64, 20, 0.15, ConsumptionMode::Accelerated);
    assert!(to_empty.state.charge < 0.15);
    let off = run(64, 1, 0.6, ConsumptionMode::Off);
    assert_eq!(off.state.charge, 0.6);
}

#[test]
fn step_rates_agree_in_energy() {
    let slow = run(64, 1, 0.6, ConsumptionMode::Realistic);
    let fast = run(256, 1, 0.6, ConsumptionMode::Realistic);
    for (a, b) in [(slow.drawn, fast.drawn), (slow.recovered, fast.recovered)] {
        assert!((a / b - 1.0).abs() < 0.01, "{a} against {b}");
    }
}

#[test]
fn two_runs_give_the_same_bits() {
    let bits = |r: Run| {
        let s = r.state;
        [s.charge, s.polarisation, s.terminal_voltage, s.torque].map(f64::to_bits)
    };
    assert_eq!(
        bits(run(64, 1, 0.6, ConsumptionMode::Realistic)),
        bits(run(64, 1, 0.6, ConsumptionMode::Realistic))
    );
}
