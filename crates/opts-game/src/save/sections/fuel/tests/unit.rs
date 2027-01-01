//! Unit tests of `opts-game/src/save/sections/fuel.rs`.

use super::*;
use opts_sim::vehicle::fuel::{FuelKind, FuelMode};

#[test]
fn the_saved_content_is_kept_and_the_live_mode_wins() {
    let mut saved = FuelState::full(FuelKind::Diesel, 250.0);
    saved.set_level(0.25);
    saved.mode = FuelMode::Off;
    let mut live = FuelState::full(FuelKind::Diesel, 250.0);
    live.mode = FuelMode::Accelerated;
    let fuel = restored(saved, Some(&live));
    assert!((fuel.level() - 0.25).abs() < 1e-6);
    assert_eq!(fuel.mode, FuelMode::Accelerated);
}

#[test]
fn without_a_live_model_the_saved_mode_is_taken() {
    let mut saved = FuelState::full(FuelKind::Electric, 100.0);
    saved.mode = FuelMode::Off;
    assert_eq!(restored(saved, None).mode, FuelMode::Off);
}

#[test]
fn the_section_round_trips_through_json() {
    let data = FuelData {
        vehicles: vec![VehicleFuel {
            id: 3,
            fuel: FuelState::full(FuelKind::Diesel, 250.0),
        }],
    };
    let text = serde_json::to_value(&data).unwrap();
    let back: FuelData = parse(&text, "fuel").unwrap();
    assert_eq!(back, data);
}
