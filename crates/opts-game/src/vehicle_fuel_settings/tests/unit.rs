//! Unit tests of `opts-game/src/vehicle_fuel_settings.rs`.

use super::*;

#[test]
fn a_missing_value_is_realistic() {
    assert_eq!(fuel_mode_of(&GameSettings::default()), FuelMode::Realistic);
}

#[test]
fn the_key_and_default_are_registered_in_the_vehicle_category() {
    let r = crate::settings_registry::SettingsRegistry::with_builtin();
    let d = r.get(FUEL_MODE_KEY).expect("registered");
    assert_eq!(d.category, C::Vehicle);
}
