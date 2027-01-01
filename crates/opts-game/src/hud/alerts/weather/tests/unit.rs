//! Unit tests of `opts-game/src/hud/alerts/weather.rs`.

use super::*;

#[test]
fn wet_and_snowy_roads_count_as_low_grip_and_dry_does_not() {
    assert!(!grip_is_low(ROAD_FRICTION));
    assert!(grip_is_low(0.55));
    assert!(grip_is_low(0.25));
}

fn visible(app: &App) -> Option<&'static str> {
    app.world().resource::<AlertQueue>().visible().map(|a| a.id)
}

#[test]
fn low_grip_and_low_visibility_raise_and_clear_their_alerts() {
    let mut app = App::new();
    app.init_resource::<Time>()
        .add_message::<RaiseAlert>()
        .add_message::<ClearAlert>()
        .init_resource::<AlertQueue>()
        .insert_resource(HudValues {
            has_vehicle: true,
            ..HudValues::default()
        })
        .add_systems(Update, (weather_alerts, update_queue).chain());
    app.update();
    assert_eq!(visible(&app), None, "dry and clear: no alert");
    {
        let mut v = app.world_mut().resource_mut::<HudValues>();
        v.road_friction = 0.55;
    }
    app.update();
    assert_eq!(visible(&app), Some(GRIP_ID));
    {
        let mut v = app.world_mut().resource_mut::<HudValues>();
        v.road_friction = ROAD_FRICTION;
        v.visibility_m = 80.0;
    }
    app.update();
    assert_eq!(visible(&app), Some(VISIBILITY_ID));
    app.world_mut().resource_mut::<HudValues>().visibility_m = f32::INFINITY;
    app.update();
    assert_eq!(visible(&app), None);
}
