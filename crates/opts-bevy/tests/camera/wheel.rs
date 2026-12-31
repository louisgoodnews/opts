//! The mouse wheel and the sub camera keys: in the cockpit the wheel zooms and never switches the
//! driver view; the page keys step through the driver views; the external wheel still zooms.

use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::input::touch::TouchPhase;
use opts_bevy::camera::mode::vehicle_views::handle_vehicle_view_wheel;

use super::*;

fn wheel_app() -> App {
    let mut app = app();
    app.add_message::<MouseWheel>();
    app.add_systems(Update, handle_vehicle_view_wheel);
    app
}

/// One wheel event of `notches` (positive = up), read by the next update.
fn wheel(app: &mut App, notches: f32) {
    app.world_mut().write_message(MouseWheel {
        unit: MouseScrollUnit::Line,
        x: 0.0,
        y: notches,
        phase: TouchPhase::Moved,
        window: Entity::PLACEHOLDER,
    });
    app.update();
}

fn sub_camera(app: &App) -> usize {
    app.world().resource::<CameraState>().sub_camera_index
}

#[test]
fn the_wheel_does_not_switch_the_driver_view() {
    let mut app = wheel_app();
    spawn_vehicle(&mut app);
    app.update();
    tap(&mut app, KeyCode::Digit2);
    assert_eq!(
        sub_camera(&app),
        1,
        "the standard driver view is shown first"
    );
    wheel(&mut app, 1.0);
    assert_eq!(
        sub_camera(&app),
        1,
        "the cockpit wheel must not change the driver view"
    );
    wheel(&mut app, -2.0);
    assert_eq!(
        sub_camera(&app),
        1,
        "the cockpit wheel must not change the driver view"
    );
}

#[test]
fn the_page_keys_step_through_the_driver_views_and_wrap() {
    let mut app = wheel_app();
    spawn_vehicle(&mut app);
    app.update();
    tap(&mut app, KeyCode::Digit2);
    assert_eq!(sub_camera(&app), 1);
    tap(&mut app, KeyCode::PageDown);
    assert_eq!(
        sub_camera(&app),
        0,
        "PageDown moves to the next driver view, wrapping"
    );
    tap(&mut app, KeyCode::PageDown);
    assert_eq!(
        sub_camera(&app),
        1,
        "PageDown moves on to the view after that"
    );
    tap(&mut app, KeyCode::PageUp);
    assert_eq!(
        sub_camera(&app),
        0,
        "PageUp moves to the previous driver view"
    );
}

#[test]
fn the_external_wheel_still_zooms() {
    let mut app = wheel_app();
    spawn_vehicle(&mut app);
    app.update();
    tap(&mut app, KeyCode::Digit3);
    let before = app.world().resource::<CameraState>().external_zoom;
    wheel(&mut app, 1.0);
    let after = app.world().resource::<CameraState>().external_zoom;
    assert!(
        after < before,
        "external wheel zooms in: {before} -> {after}"
    );
}
