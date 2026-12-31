//! The anti-aliasing setting: the texts round-trip, the default is MSAA 4x on the main camera, and
//! a change of the mode changes the camera's [`Msaa`] and [`Smaa`] components.

use opts_anti_alias::{AaMode, AntiAliasPlugin};
use opts_bevy::bevy::anti_alias::smaa::Smaa;
use opts_bevy::bevy::prelude::*;
use opts_bevy::MainCamera;

fn app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins).add_plugins(AntiAliasPlugin);
    app
}

fn main_camera(app: &mut App) -> Entity {
    app.world_mut().spawn((MainCamera, Msaa::Off)).id()
}

#[test]
fn the_texts_round_trip_and_unknown_texts_are_refused() {
    for mode in AaMode::ALL {
        assert_eq!(AaMode::parse(mode.name()), Some(mode));
    }
    assert_eq!(AaMode::parse(" smaa "), Some(AaMode::Smaa));
    assert_eq!(AaMode::parse("taa"), None);
    assert_eq!(AaMode::parse("true"), None);
}

#[test]
fn the_default_is_msaa_four_and_is_applied_to_the_main_camera() {
    assert_eq!(AaMode::default(), AaMode::Msaa4);
    let mut app = app();
    let cam = main_camera(&mut app);
    app.update();
    assert_eq!(app.world().get::<Msaa>(cam), Some(&Msaa::Sample4));
    assert!(app.world().get::<Smaa>(cam).is_none());
}

#[test]
fn each_mode_sets_the_camera_components() {
    let mut app = app();
    let cam = main_camera(&mut app);

    *app.world_mut().resource_mut::<AaMode>() = AaMode::Smaa;
    app.update();
    assert_eq!(app.world().get::<Msaa>(cam), Some(&Msaa::Off));
    assert!(app.world().get::<Smaa>(cam).is_some());

    *app.world_mut().resource_mut::<AaMode>() = AaMode::Off;
    app.update();
    assert_eq!(app.world().get::<Msaa>(cam), Some(&Msaa::Off));
    assert!(app.world().get::<Smaa>(cam).is_none());

    *app.world_mut().resource_mut::<AaMode>() = AaMode::Msaa4;
    app.update();
    assert_eq!(app.world().get::<Msaa>(cam), Some(&Msaa::Sample4));
    assert!(app.world().get::<Smaa>(cam).is_none());
}

#[test]
fn other_cameras_are_left_alone() {
    let mut app = app();
    let other = app.world_mut().spawn(Msaa::Off).id();
    *app.world_mut().resource_mut::<AaMode>() = AaMode::Smaa;
    app.update();
    assert_eq!(app.world().get::<Msaa>(other), Some(&Msaa::Off));
    assert!(app.world().get::<Smaa>(other).is_none());
}
