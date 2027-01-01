//! Unit tests of `opts-sim/src/hvac.rs`.

use super::*;

#[test]
fn heater_raises_cabin_temp_toward_setpoint() {
    let mut climate = CabinClimate::new(2.0);
    climate.setpoint_c = 22.0;
    climate.heater_on = true;
    let start = climate.cabin_temp_c();
    for _ in 0..60 {
        climate.step(1.0);
    }
    assert!(
        climate.cabin_temp_c() > start + 10.0,
        "expected heater to raise cabin temp, got {}",
        climate.cabin_temp_c()
    );
    assert!(climate.cabin_temp_c() <= climate.setpoint_c + 1e-3);
}

#[test]
fn heater_off_relaxes_toward_ambient_plus_passengers() {
    let mut climate = CabinClimate::new(5.0);
    climate.passengers = 25;
    climate.heater_on = false;
    let start = climate.cabin_temp_c();
    for _ in 0..120 {
        climate.step(1.0);
    }
    assert!(climate.cabin_temp_c() > start);
    assert!(climate.cabin_temp_c() <= 8.0 + 1e-3);
}

#[test]
fn ac_cools_cabin_temp_toward_setpoint() {
    let mut climate = CabinClimate::new(32.0);
    climate.setpoint_c = 20.0;
    climate.ac_on = true;
    let start = climate.cabin_temp_c();
    for _ in 0..60 {
        climate.step(1.0);
    }
    assert!(
        climate.cabin_temp_c() < start - 6.0,
        "expected AC to cool cabin temp, got {}",
        climate.cabin_temp_c()
    );
    assert!(climate.cabin_temp_c() >= climate.setpoint_c - 1e-3);
}

#[test]
fn zero_or_negative_dt_is_a_noop() {
    let mut climate = CabinClimate::new(0.0);
    climate.heater_on = true;
    climate.step(0.0);
    climate.step(-5.0);
    assert_eq!(climate.cabin_temp_c(), 0.0);
}
