//! Lighting-quality settings tests (moved out of `settings_registry/tests` to keep the
//! `opts-game` source budget, M-0122): the custom mode applies live, the bloom and anti-aliasing
//! texts reach the camera, and the mode changes copy or restart the level.

use bevy::prelude::*;
use opts_bevy::light_quality::{
    ladder_preset, BloomLevel, GovernorState, LightMode, LightQuality, LightQualityInput, Shafts,
};
use opts_game::settings::GameSettings;
use opts_game::settings_registry::descriptor::{Apply, Category};
use opts_game::settings_registry::lighting;
use opts_game::settings_registry::lighting::LightQualityGamePlugin;
use opts_game::settings_registry::{
    apply_change, ChangeSource, SettingChanged, SettingsCapabilities, SettingsRegistry,
};

fn app() -> App {
    opts_game::isolation::isolate_user_dirs();
    let mut app = App::new();
    app.insert_resource(SettingsRegistry::with_builtin())
        .insert_resource(SettingsCapabilities::default())
        .insert_resource(GameSettings::default())
        .init_resource::<Time<bevy::time::Real>>()
        .add_message::<SettingChanged>()
        .add_plugins(LightQualityGamePlugin);
    app.update();
    app
}

fn set(app: &mut App, key: &str, value: &str) {
    apply_change(app.world_mut(), key, Some(value), ChangeSource::Protocol)
        .unwrap_or_else(|e| panic!("{key}={value}: {e:?}"));
}

fn quality(app: &App) -> LightQuality {
    *app.world().resource::<LightQuality>()
}

mod bloom;
mod keys;
mod modes;
