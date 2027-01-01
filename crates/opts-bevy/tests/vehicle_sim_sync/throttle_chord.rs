//! Ctrl+W is the wiper key (OPTS-274): it must not press the throttle, which is on W alone.

use super::*;
use bevy::input::{
    keyboard::{Key, KeyboardInput, NativeKey},
    ButtonState,
};

/// Sends the key event that the window would send; the input plugin turns it into key state.
fn send(app: &mut App, key_code: KeyCode, state: ButtonState) {
    app.world_mut().write_message(KeyboardInput {
        key_code,
        logical_key: Key::Unidentified(NativeKey::Unidentified),
        state,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
}

fn press(app: &mut App, key: KeyCode) {
    send(app, key, ButtonState::Pressed);
}

fn release(app: &mut App, key: KeyCode) {
    send(app, key, ButtonState::Released);
}

fn throttle(app: &mut App) -> f32 {
    let mut query = app
        .world_mut()
        .query_filtered::<&VehicleController, With<PlayerVehicle>>();
    let controller = query.single(app.world()).expect("one player vehicle");
    controller.sim.inputs.throttle()
}

fn app_with_bus() -> App {
    let mut app = create_test_app();
    app.world_mut().spawn((
        VehicleController::standard_bus(11_500.0, 5.85),
        Transform::default(),
        PlayerVehicle,
    ));
    app.update();
    app
}

#[test]
fn ctrl_and_the_throttle_key_do_not_press_the_pedal() {
    let mut app = app_with_bus();
    press(&mut app, KeyCode::ControlLeft);
    app.update();
    press(&mut app, KeyCode::KeyW);
    for _ in 0..10 {
        app.update();
    }
    assert_eq!(throttle(&mut app), 0.0, "Ctrl+W pressed the throttle");
    // Letting go of Ctrl first must not turn the rest of the press into throttle.
    release(&mut app, KeyCode::ControlLeft);
    for _ in 0..10 {
        app.update();
    }
    assert_eq!(throttle(&mut app), 0.0, "W kept from Ctrl+W is no throttle");
    // A new press of W alone is the throttle again.
    release(&mut app, KeyCode::KeyW);
    app.update();
    press(&mut app, KeyCode::KeyW);
    for _ in 0..10 {
        app.update();
    }
    assert!(throttle(&mut app) > 0.0, "W alone is the throttle");
}

#[test]
fn ctrl_pressed_while_driving_keeps_the_throttle() {
    let mut app = app_with_bus();
    press(&mut app, KeyCode::KeyW);
    for _ in 0..10 {
        app.update();
    }
    let before = throttle(&mut app);
    press(&mut app, KeyCode::ControlLeft);
    for _ in 0..3 {
        app.update();
    }
    assert!(before > 0.0);
    assert!(
        throttle(&mut app) >= before,
        "Ctrl for another key (such as Ctrl+L) must not release the pedal"
    );
}
