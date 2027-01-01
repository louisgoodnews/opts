//! Unit tests of `opts-sim/src/vehicle/brakes.rs`.

use super::*;

#[test]
fn the_pressure_builds_up_and_falls_with_its_time_constants() {
    let mut b = BrakeSystem::default();
    let caps = [60_000.0, 60_000.0];
    let lim = [1.0e9, 1.0e9];
    // After one apply time constant the pressure is 63 % of the pedal.
    for _ in 0..30 {
        b.step(1.0, &caps, &lim, 0.01);
    }
    assert!((b.pressure - 0.632).abs() < 0.01, "{}", b.pressure);
    for _ in 0..600 {
        b.step(1.0, &caps, &lim, 0.01);
    }
    assert_eq!(b.pressure, 1.0);
    // Released: falling with the shorter constant.
    for _ in 0..20 {
        b.step(0.0, &caps, &lim, 0.01);
    }
    assert!((b.pressure - 0.368).abs() < 0.01, "{}", b.pressure);
}

#[test]
fn an_axle_is_held_at_what_its_tyres_carry() {
    let mut b = BrakeSystem {
        pressure: 1.0,
        ..BrakeSystem::default()
    };
    let total = b.step(1.0, &[60_000.0, 60_000.0], &[20_000.0, 90_000.0], 0.01);
    assert_eq!(b.axle_forces_n, vec![20_000.0, 60_000.0]);
    assert_eq!(b.axle_limited, vec![true, false]);
    assert_eq!(total, 80_000.0);
}
