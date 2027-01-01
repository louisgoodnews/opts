//! Unit tests of `opts-game/src/hud/fuel_hud.rs`.

use super::*;
use opts_sim::vehicle::fuel::FuelKind;

#[test]
fn no_model_or_mode_off_gives_no_readout() {
    assert_eq!(readout(None), None);
    let mut off = FuelState::full(FuelKind::Diesel, 250.0);
    off.mode = FuelMode::Off;
    assert_eq!(readout(Some(&off)), None);
}

#[test]
fn the_level_is_a_percentage_and_the_low_flag_follows_the_threshold() {
    let mut fuel = FuelState::full(FuelKind::Diesel, 200.0);
    fuel.set_level(0.5);
    let half = readout(Some(&fuel)).expect("shown");
    assert!((half.percent - 50.0).abs() < 1e-4);
    assert!(!half.low);
    fuel.set_level(0.1);
    assert!(readout(Some(&fuel)).expect("shown").low);
}
