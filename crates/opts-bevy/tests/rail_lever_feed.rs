//! The rail lever reaches the tram's scripts (M-0161): a step of the power lever changes the
//! `throttle` and `brake` variables the scripts read, through the same feed as the pedals.

use std::time::Duration;

use bevy::{input::ButtonInput, prelude::*, time::TimeUpdateStrategy};
use opts_bevy::action_keys::ActionKeys;
use opts_bevy::rail_controls::{apply_keys, RailControls};
use opts_bevy::{
    vehicle_physics_step_system, PlayerVehicle, ScriptStartup, VehicleController,
    VehicleScriptPlugin, VehicleScripts,
};
use opts_sim::script::ScriptEngine;

fn app() -> App {
    let mut app = App::new();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
        1.0 / 60.0,
    )));
    app.add_plugins(MinimalPlugins)
        .add_plugins(VehicleScriptPlugin)
        .add_systems(FixedUpdate, vehicle_physics_step_system);
    app
}

/// A player vehicle whose script copies `throttle` and `brake` into its own variables.
fn tram(app: &mut App) -> Entity {
    let src = "{frame}\n(L.L.throttle) (S.L.seen_throttle)\n(L.L.brake) (S.L.seen_brake)\n{end}";
    let mut controller = VehicleController::standard_bus(11_500.0, 5.85);
    controller.inputs_mut().set_parking_brake(false);
    let (mut engine, diags) = ScriptEngine::from_sources(&[("tram.osc", src)]);
    assert!(diags.is_empty(), "{diags:?}");
    engine.run_init();
    app.world_mut()
        .spawn((
            controller,
            VehicleScripts::new(engine),
            ScriptStartup::default(),
            PlayerVehicle,
        ))
        .id()
}

fn get(app: &App, e: Entity, name: &str) -> f32 {
    let scripts = app.world().get::<VehicleScripts>(e).expect("scripts");
    let v = scripts.engine.lock().expect("engine").get(name);
    v
}

/// One frame of the rail keys with `key` held for `dt` seconds, then the scripts run.
fn press(app: &mut App, e: Entity, controls: &mut RailControls, key: KeyCode, dt: f32) {
    let mut keys = ButtonInput::<KeyCode>::default();
    keys.press(key);
    let action_keys = ActionKeys::default();
    {
        let mut controller = app
            .world_mut()
            .get_mut::<VehicleController>(e)
            .expect("controller");
        apply_keys(controls, controller.inputs_mut(), &keys, &action_keys, dt);
    }
    for _ in 0..2 {
        app.update();
    }
}

#[test]
fn a_lever_step_towards_traction_changes_the_throttle_the_scripts_read() {
    let mut app = app();
    let e = tram(&mut app);
    let mut controls = RailControls::default();
    press(&mut app, e, &mut controls, KeyCode::KeyQ, 0.5);
    assert!((controls.lever - 0.25).abs() < 1e-6);
    assert!((get(&app, e, "seen_throttle") - 0.25).abs() < 1e-6);
    assert_eq!(get(&app, e, "seen_brake"), 0.0);
}

#[test]
fn a_lever_step_towards_braking_changes_the_brake_and_not_the_throttle() {
    let mut app = app();
    let e = tram(&mut app);
    let mut controls = RailControls::default();
    press(&mut app, e, &mut controls, KeyCode::KeyZ, 0.5);
    assert!((controls.lever + 0.25).abs() < 1e-6);
    assert!((get(&app, e, "seen_brake") - 0.25).abs() < 1e-6);
    assert_eq!(get(&app, e, "seen_throttle"), 0.0);
}
