//! Limits of the step: battery window, regeneration, ASR, ABS, generator and consumption modes.

use super::tests::{assert_balances, bus, hold, DT};
use super::*;
use crate::limits::ActiveLimit;
use crate::{mode::ACCELERATED_FACTOR, ConsumptionMode};

fn inputs(demand: f64, motor_speed: f64, braking: bool) -> DriveInputs {
    DriveInputs {
        demand,
        motor_speed,
        braking,
        auxiliary_load: 8_000.0,
        ..DriveInputs::default()
    }
}

#[test]
fn drive_power_stops_at_the_discharge_current() {
    let (_, out) = hold(0.6, inputs(1.0, 200.0, false));
    assert!((out.battery_current - 350.0).abs() < 1e-3, "{out:?}");
    assert_eq!(out.limit, ActiveLimit::BatteryDischarge);
    assert_eq!(out.auxiliary_power, 8_000.0);
}

#[test]
fn brake_power_stops_at_the_charge_current() {
    let (_, out) = hold(0.6, inputs(1.0, 200.0, true));
    assert!((out.battery_current + 250.0).abs() < 0.05, "{out:?}");
    assert_eq!(out.limit, ActiveLimit::BatteryCharge);
    assert!((-out.motor_torque - out.regeneration_available).abs() < 1.0);
}

#[test]
fn a_full_battery_takes_nothing_and_the_auxiliaries_run_on_braking() {
    let spec = bus();
    let mut state = DriveState::new(&spec, 1.0);
    // The first steps, until the lagged torque covers the auxiliaries, draw a little charge, which may come back.
    for index in 0..640 {
        let full = state.charge >= spec.get().battery.max_charge;
        let out = step(&spec, &mut state, &inputs(1.0, 200.0, true), DT);
        assert!(!full || out.battery_current >= -1e-9, "{out:?}");
        assert!(state.charge <= spec.get().battery.max_charge + 1e-12);
        assert_balances(&out);
        if index >= 320 {
            assert!(out.battery_power.abs() < 1.0, "{out:?}");
            assert!((out.recovered_power - 8_000.0).abs() < 1.0);
        }
    }
}

#[test]
fn an_empty_battery_gives_no_drive_torque_but_brakes() {
    for speed in [0.0, 100.0, 250.0] {
        let (state, out) = hold(0.0, inputs(1.0, speed, false));
        assert!((-5.0..=0.0).contains(&out.motor_torque), "{out:?}");
        assert_eq!(out.limit, ActiveLimit::Blocked);
        assert_eq!((out.battery_power, out.auxiliary_power), (0.0, 0.0));
        assert_eq!(state.charge, 0.1);
    }
    let (state, out) = hold(0.0, inputs(1.0, 100.0, true));
    assert!(out.battery_power < 0.0 && state.charge > 0.1);
}

#[test]
fn weak_braking_on_an_empty_battery_feeds_the_auxiliaries_in_part() {
    let (_, out) = hold(0.0, inputs(0.05, 100.0, true));
    assert!(out.auxiliary_power > 1_000.0 && out.auxiliary_power < 8_000.0);
    assert!((out.motor_torque + 60.0).abs() < 1.0, "{out:?}");
}

#[test]
fn asr_scales_the_drive_torque_at_once_and_abs_stops_regeneration() {
    let spec = bus();
    let (mut state, _) = hold(0.6, inputs(1.0, 50.0, false));
    let asr = DriveInputs {
        traction_share: 0.25,
        ..inputs(1.0, 50.0, false)
    };
    let out = step(&spec, &mut state, &asr, DT);
    assert!((out.motor_torque - 300.0).abs() < 1e-9, "{out:?}");
    let abs = DriveInputs {
        regeneration_allowed: false,
        ..inputs(1.0, 50.0, true)
    };
    let out = step(&spec, &mut state, &abs, DT);
    assert_eq!((out.motor_torque, out.regeneration_available), (0.0, 0.0));
    assert_eq!(out.limit, ActiveLimit::RegenerationLocked);
}

#[test]
fn a_generator_charges_the_battery_and_its_excess_is_refused() {
    let with = |generator_power| DriveInputs {
        generator_power,
        ..inputs(0.0, 0.0, false)
    };
    let (_, out) = hold(0.6, with(50_000.0));
    assert!(
        (out.battery_power + 50_000.0 - 8_300.0).abs() < 1e-6,
        "{out:?}"
    );
    let (_, out) = hold(1.0, with(50_000.0));
    assert!((out.generator_power - 8_300.0).abs() < 1e-6, "{out:?}");
}

#[test]
fn modes_scale_the_change_of_charge_and_keep_the_power() {
    for load in [inputs(1.0, 200.0, false), inputs(1.0, 200.0, true)] {
        let run = |mode| {
            let spec = bus();
            let mut state = DriveState::new(&spec, 0.6);
            let out = step(&spec, &mut state, &DriveInputs { mode, ..load }, DT);
            (state.charge - 0.6, out)
        };
        let (off, off_out) = run(ConsumptionMode::Off);
        let (real, real_out) = run(ConsumptionMode::Realistic);
        let (fast, fast_out) = run(ConsumptionMode::Accelerated);
        assert_eq!(off, 0.0);
        assert!(real != 0.0);
        assert!((fast / real - ACCELERATED_FACTOR).abs() < 1e-6);
        assert_eq!(off_out, real_out);
        assert_eq!(fast_out, real_out);
    }
}

#[test]
fn mode_off_keeps_the_limits_of_an_empty_and_a_full_battery() {
    let off = |braking| DriveInputs {
        mode: ConsumptionMode::Off,
        ..inputs(1.0, 200.0, braking)
    };
    let (state, out) = hold(0.0, off(false));
    assert_eq!((state.charge, out.battery_power), (0.1, 0.0));
    let (state, out) = hold(1.0, off(true));
    assert_eq!(state.charge, 0.95);
    assert!(out.battery_power.abs() < 1e-3, "{out:?}");
}
