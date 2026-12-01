//! The setting *Breakdowns* (M-0157): whether the player's electrics can fail while driving. Off
//! by default; the model and the decision are in `docs/src/simulation/breakdowns.md`. The value
//! reaches the bridge of the scripts through [`sync_breakdown_mode`].

use bevy::prelude::*;
use opts_bevy::vehicle_script::BreakdownSetting;
use opts_sim::vehicle::breakdown::BreakdownMode;

use crate::settings::GameSettings;
use crate::settings_registry::descriptor::{
    opt, Category as C, SettingDescriptor as D, SettingKind as K,
};

/// `vehicle.breakdowns`: `off` (the default) or `on`.
pub const BREAKDOWNS_KEY: &str = "vehicle.breakdowns";

const BREAKDOWN_MODES: &[crate::settings_registry::EnumOption] = &[
    opt("off", "set-opt-breakdowns-off"),
    opt("on", "set-opt-breakdowns-on"),
];

/// The descriptor of the setting.
#[must_use]
pub fn descriptors() -> Vec<D> {
    vec![D::new(
        BREAKDOWNS_KEY,
        K::Enum(BREAKDOWN_MODES),
        "off",
        C::Vehicle,
        41,
        "set-vehicle-breakdowns",
        "set-vehicle-breakdowns-desc",
    )
    .keywords(&[
        "breakdown",
        "failure",
        "electrics",
        "repair",
        "fault",
        "defect",
    ])]
}

/// The stored choice (`off` for a missing or unknown value).
#[must_use]
pub fn breakdown_mode_of(settings: &GameSettings) -> BreakdownMode {
    settings
        .raw(BREAKDOWNS_KEY)
        .map_or(BreakdownMode::Off, |v| BreakdownMode::parse(&v))
}

/// Gives the bridge the chosen mode each frame. Without the vehicle scripts' plugin (a test app)
/// there is no bridge to tell, so the system does nothing.
pub fn sync_breakdown_mode(settings: Res<GameSettings>, setting: Option<ResMut<BreakdownSetting>>) {
    let Some(mut setting) = setting else {
        return;
    };
    let mode = breakdown_mode_of(&settings);
    if setting.0 != mode {
        setting.0 = mode;
    }
}

#[cfg(test)]
mod tests {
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
}
