//! Unit tests of `opts-game/src/in_game/world.rs`.

use super::*;
use opts_bevy::{CalendarDate, EnvironmentChange, EnvironmentPlugin};

#[test]
fn the_light_follows_the_sun_and_weather() {
    let night = fallback_lighting(-30.0, 0.0, WeatherKind::Clear);
    assert_eq!(night.illuminance, 0.0, "the moon is the night light");
    assert_eq!(night.ambient_brightness, 120.0);
    let noon = fallback_lighting(60.0, 180.0, WeatherKind::Clear);
    assert_eq!(noon.illuminance, 18_000.0);
    let grey = fallback_lighting(60.0, 180.0, WeatherKind::Rain);
    assert_eq!(grey.illuminance, 7_000.0);
    assert_eq!(grey.ambient_brightness, 380.0);
    // Low sun: warm and dimmer through the twilight.
    let low = fallback_lighting(5.0, 90.0, WeatherKind::Clear);
    assert!(low.illuminance > 0.0 && low.illuminance <= 12_000.0);
    assert!(fallback_lighting(1.0, 90.0, WeatherKind::Clear).illuminance < low.illuminance);
}

#[test]
fn the_system_updates_the_light_when_the_time_changes() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(EnvironmentPlugin)
        .add_systems(
            Update,
            update_fallback_light.after(opts_bevy::EnvironmentSet),
        );
    app.world_mut().write_message(EnvironmentChange::reset(
        CalendarDate::new(1994, 6, 1),
        12.0 * 3600.0,
        "Clear Summer Day",
    ));
    spawn_atmosphere_and_lighting(&mut app.world_mut().commands());
    app.update();
    let illum = |app: &mut App| {
        app.world_mut()
            .query_filtered::<&DirectionalLight, With<FallbackLight>>()
            .single(app.world())
            .expect("light")
            .illuminance
    };
    assert_eq!(illum(&mut app), 18_000.0);
    app.world_mut().write_message(EnvironmentChange {
        seconds_of_day: Some(23.0 * 3600.0),
        ..default()
    });
    app.update();
    assert_eq!(illum(&mut app), 0.0);
    assert_eq!(
        app.world().resource::<GlobalAmbientLight>().brightness,
        120.0
    );
}
