//! Unit tests of `opts-game/src/vehicle_breakdown_settings.rs`.

use super::*;

#[test]
fn the_default_is_off() {
    assert_eq!(
        breakdown_mode_of(&GameSettings::default()),
        BreakdownMode::Off
    );
    assert_eq!(BreakdownSetting::default().0, BreakdownMode::Off);
}

#[test]
fn the_registered_default_is_off_in_the_vehicle_category() {
    let r = crate::settings_registry::SettingsRegistry::with_builtin();
    let d = r.get(BREAKDOWNS_KEY).expect("registered");
    assert_eq!(d.category, C::Vehicle);
    assert_eq!(d.default, "off");
}
