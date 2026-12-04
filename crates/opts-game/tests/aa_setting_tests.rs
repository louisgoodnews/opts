//! The `graphics.aa` setting (M-0122): the protocol texts reach the stored value, the default is
//! MSAA 4x on the main camera, and a change of the value changes the camera's components.

use bevy::anti_alias::smaa::Smaa;
use bevy::prelude::*;
use opts_anti_alias::{AaMode, AntiAliasPlugin};
use opts_bevy::MainCamera;
use opts_game::settings::GameSettings;
use opts_game::settings_registry::lighting::{aa_of, LightQualityGamePlugin, AA_KEY};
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
        .add_plugins((LightQualityGamePlugin, AntiAliasPlugin));
    app.world_mut().spawn((MainCamera, Msaa::Off));
    app.update();
    app
}

fn set(app: &mut App, text: &str) {
    apply_change(app.world_mut(), AA_KEY, Some(text), ChangeSource::Protocol)
        .unwrap_or_else(|e| panic!("{AA_KEY}={text}: {e:?}"));
    app.update();
}

fn camera(app: &mut App) -> Entity {
    let world = app.world_mut();
    world
        .query_filtered::<Entity, With<MainCamera>>()
        .single(world)
        .expect("one main camera")
}

#[test]
fn every_text_round_trips_through_the_setting() {
    let mut app = app();
    for mode in AaMode::ALL {
        set(&mut app, mode.name());
        assert_eq!(aa_of(app.world().resource::<GameSettings>()), mode);
    }
}

#[test]
fn an_unknown_text_is_refused_and_the_value_stays() {
    let mut app = app();
    set(&mut app, "smaa");
    let refused = apply_change(app.world_mut(), AA_KEY, Some("taa"), ChangeSource::Protocol);
    assert!(refused.is_err(), "graphics.aa = taa must be rejected");
    assert_eq!(aa_of(app.world().resource::<GameSettings>()), AaMode::Smaa);
}

#[test]
fn the_default_is_msaa_four_and_is_applied_to_the_main_camera() {
    let mut app = app();
    assert_eq!(aa_of(app.world().resource::<GameSettings>()), AaMode::Msaa4);
    app.update();
    let cam = camera(&mut app);
    assert_eq!(app.world().get::<Msaa>(cam), Some(&Msaa::Sample4));
    assert!(app.world().get::<Smaa>(cam).is_none());
}

#[test]
fn a_changed_value_changes_the_camera_antialiasing_components() {
    let mut app = app();
    let cam = camera(&mut app);
    set(&mut app, "smaa");
    assert_eq!(app.world().get::<Msaa>(cam), Some(&Msaa::Off));
    assert!(app.world().get::<Smaa>(cam).is_some());
    set(&mut app, "off");
    assert_eq!(app.world().get::<Msaa>(cam), Some(&Msaa::Off));
    assert!(app.world().get::<Smaa>(cam).is_none());
}
