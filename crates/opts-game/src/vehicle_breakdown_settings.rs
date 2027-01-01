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
#[path = "vehicle_breakdown_settings/tests/unit.rs"]
mod tests;
