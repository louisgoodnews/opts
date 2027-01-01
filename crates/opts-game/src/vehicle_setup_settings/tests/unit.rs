//! Unit tests of `opts-game/src/vehicle_setup_settings.rs`.

use super::*;

#[test]
fn defaults_match_the_resource_default() {
    assert_eq!(setup_of(&GameSettings::default()), VehicleSetup::default());
}

#[test]
fn the_keys_and_defaults_are_in_the_registry() {
    let r = crate::settings_registry::SettingsRegistry::with_builtin();
    for key in [SETUP_KEY, FUEL_KEY, LIGHTS_KEY] {
        let d = r.get(key).unwrap_or_else(|| panic!("{key} registered"));
        assert_eq!(d.category, C::Vehicle);
    }
}
