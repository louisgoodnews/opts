//! The cockpit zoom (OPTS-307): the wheel changes the field of view of the driver view only, the
//! zoom is a temporary factor that never touches the stored viewpoint, it is back at its default
//! with Shift+Space and on a mode change, and no wheel zooms while a menu or the map is open.

use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::input::touch::TouchPhase;
use opts_bevy::camera::mode::vehicle_views::{handle_vehicle_view_wheel, COCKPIT_ZOOM_RANGE};
use opts_bevy::reporting::{not_modal_active, MenuModalActive};

use super::*;

fn zoom_app() -> App {
    let mut app = app();
    app.add_message::<MouseWheel>();
    app.add_systems(Update, handle_vehicle_view_wheel.run_if(not_modal_active));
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

fn cockpit_zoom(app: &App) -> f32 {
    app.world().resource::<CameraState>().cockpit_zoom
}

fn shift_space(app: &mut App) {
    {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::ShiftLeft);
        keys.press(KeyCode::Space);
    }
    app.update();
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.release(KeyCode::ShiftLeft);
    keys.release(KeyCode::Space);
    keys.clear();
}

/// A cockpit view with the driver's viewpoint stored as `fov` (degrees).
fn cockpit_with_stored_fov(app: &mut App, fov: f32) {
    spawn_vehicle(app);
    app.update();
    tap(app, KeyCode::Digit2);
    let mut vp = app.world_mut().resource_mut::<opts_bevy::ViewpointState>();
    vp.committed.fov_deg = Some(fov);
    vp.active.fov_deg = Some(fov);
}

#[test]
fn the_cockpit_wheel_zooms_in_and_out_within_the_limits() {
    let mut app = zoom_app();
    spawn_vehicle(&mut app);
    app.update();
    tap(&mut app, KeyCode::Digit2);
    assert_eq!(
        cockpit_zoom(&app),
        1.0,
        "the cockpit starts at the view's own field of view"
    );
    wheel(&mut app, 1.0);
    let zoomed_in = cockpit_zoom(&app);
    assert!(zoomed_in < 1.0, "a notch up zooms in: {zoomed_in}");
    wheel(&mut app, 20.0);
    assert_eq!(
        cockpit_zoom(&app),
        COCKPIT_ZOOM_RANGE.0,
        "zooming in stops at the limit"
    );
    wheel(&mut app, -40.0);
    assert_eq!(
        cockpit_zoom(&app),
        COCKPIT_ZOOM_RANGE.1,
        "zooming out stops at the limit"
    );
}

#[test]
fn the_cockpit_zoom_leaves_the_stored_viewpoint_alone() {
    let mut app = zoom_app();
    cockpit_with_stored_fov(&mut app, 70.0);
    wheel(&mut app, 3.0);
    assert!(cockpit_zoom(&app) < 1.0, "the wheel zoomed");
    let vp = app.world().resource::<opts_bevy::ViewpointState>();
    assert_eq!(
        vp.active.fov_deg,
        Some(70.0),
        "the zoom is not written into the viewpoint"
    );
    assert_eq!(vp.committed.fov_deg, Some(70.0), "the zoom is not saved");
}

#[test]
fn shift_space_returns_the_cockpit_zoom_to_normal() {
    let mut app = zoom_app();
    spawn_vehicle(&mut app);
    app.update();
    tap(&mut app, KeyCode::Digit2);
    wheel(&mut app, 3.0);
    assert!(cockpit_zoom(&app) < 1.0);
    shift_space(&mut app);
    assert_eq!(
        cockpit_zoom(&app),
        1.0,
        "Shift+Space gives the view its default field of view"
    );
}

#[test]
fn a_mode_change_returns_the_cockpit_zoom_to_normal() {
    let mut app = zoom_app();
    spawn_vehicle(&mut app);
    app.update();
    tap(&mut app, KeyCode::Digit2);
    wheel(&mut app, -2.0);
    assert!(cockpit_zoom(&app) > 1.0);
    tap(&mut app, KeyCode::Digit3);
    tap(&mut app, KeyCode::Digit2);
    assert_eq!(
        cockpit_zoom(&app),
        1.0,
        "a new visit to the cockpit starts unzoomed"
    );
}

#[test]
fn no_wheel_zooms_while_a_menu_or_the_map_is_open() {
    let mut app = zoom_app();
    app.insert_resource(MenuModalActive(true));
    spawn_vehicle(&mut app);
    app.update();
    tap(&mut app, KeyCode::Digit2);
    wheel(&mut app, 2.0);
    assert_eq!(
        cockpit_zoom(&app),
        1.0,
        "the wheel must not zoom behind an open menu"
    );
    app.insert_resource(MenuModalActive(false));
    wheel(&mut app, 2.0);
    assert!(
        cockpit_zoom(&app) < 1.0,
        "the wheel zooms again once the menu is closed"
    );
}
