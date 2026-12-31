//! Keyboard driver input ingestion for the player's vehicle.

use bevy::prelude::*;
use opts_sim::vehicle::inputs::GearPosition;
use opts_sim::VehicleInputs;

use super::controller::{PlayerVehicle, VehicleController, VehicleInputConfig};
use crate::action_keys::ActionKeys;
use crate::toast_request::ToastRequest;

/// What the keyboard input system reads and writes of the player's vehicle.
type PlayerInput<'a> = (
    &'a mut VehicleController,
    Option<&'a VehicleInputConfig>,
    Option<&'a mut crate::rail_controls::RailControls>,
);

/// Systems that poll desktop keyboard inputs and translate them to [`opts_sim::vehicle::inputs::VehicleInputs`].
pub fn vehicle_input_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    action_keys: Option<Res<crate::action_keys::ActionKeys>>,
    time: Res<Time>,
    mut remote: ResMut<crate::vehicle_remote::RemoteControls>,
    mut query: Query<PlayerInput, With<PlayerVehicle>>,
    mut toasts: Option<ResMut<Messages<ToastRequest>>>,
    mut throttle_in_chord: Local<bool>,
) {
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }

    let default_config = VehicleInputConfig::default();

    for (mut controller, config_opt, rail) in &mut query {
        let config = config_opt.unwrap_or(&default_config);
        // The refuel action (M-0123) fills the vehicle's fuel model; a rail vehicle has one too.
        // A refused refuel (the vehicle moves) says so in a toast (M-0123).
        if crate::action_keys::resolve(&action_keys).just_pressed(&keyboard, "refuel")
            && !controller.sim.refuel()
        {
            if let Some(toasts) = toasts.as_mut() {
                toasts.write(ToastRequest {
                    key: (
                        "hud-refuel-refused",
                        "Refuel refused: stop the vehicle first.",
                    ),
                    duration_secs: 4.0,
                    above_modal: false,
                });
            }
        }
        let inputs = controller.inputs_mut();
        // A rail vehicle has a power lever and a direction selector, no pedals, no parking brake
        // and no steering (`crate::rail_controls`).
        if let Some(mut rail) = rail {
            crate::rail_controls::apply_keys(
                &mut rail,
                inputs,
                &keyboard,
                crate::action_keys::resolve(&action_keys),
                dt,
            );
            remote.apply(inputs, dt);
            continue;
        }

        let reg = crate::action_keys::resolve(&action_keys);
        // 1 to 3. Pedals and steering wheel, from the driving actions.
        let throttle_pressed = throttle_held(&mut throttle_in_chord, &keyboard, reg);
        apply_pedals_and_steering(inputs, config, &keyboard, reg, throttle_pressed, dt);

        // 4. Parking brake toggle (the `parking_brake` action, `.` by default)
        if reg.just_pressed(&keyboard, "parking_brake") {
            let current_park = inputs.is_parking_brake_engaged();
            inputs.set_parking_brake(!current_park);
        }

        // 5. Gear selector (the gear actions; digits belong to the camera modes)
        apply_gear_keys(inputs, &keyboard, reg);

        // 5b. Tempomat / cruise control (ISS-194, decision 0086): `K` toggles speed hold.
        let brake_pressed = reg.pressed_any_modifier(&keyboard, "brake")
            || reg.pressed_any_modifier(&keyboard, "brake_alt");
        let speed_mps = controller.sim.chassis.forward_speed_m_s();
        let gear = controller.sim.inputs.gear();
        if reg.just_pressed_any_modifier(&keyboard, "tempomat") {
            controller.tempomat.toggle(speed_mps, gear);
        }
        if reg.just_pressed_any_modifier(&keyboard, "lane_assist") {
            controller.lane_assist.toggle();
        }
        if let Some(hold_throttle) =
            controller
                .tempomat
                .update(speed_mps, gear, throttle_pressed, brake_pressed, dt)
        {
            controller.inputs_mut().set_throttle(hold_throttle);
        }

        // 6. Remote controls (control protocol `drive.*`): held pedals override the keyboard on
        // their axis, gear and parking brake requests are applied once. Same system, same gates.
        remote.apply(controller.inputs_mut(), dt);
    }
}

/// Whether a throttle key is held as the pedal. A press that began while Ctrl was held belongs to
/// a key combination (Ctrl+W steps the wipers, ISS-274) and stays one until the key is pressed
/// again; Ctrl pressed later, for another combination, does not release the pedal. `in_chord`
/// remembers how the last press began.
fn throttle_held(in_chord: &mut bool, keys: &ButtonInput<KeyCode>, reg: &ActionKeys) -> bool {
    const IDS: [&str; 2] = ["throttle", "throttle_alt"];
    if IDS.iter().any(|id| reg.just_pressed_any_modifier(keys, id)) {
        let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
        // A throttle that the player bound to a Ctrl combination is still the throttle.
        *in_chord = ctrl && !IDS.iter().any(|id| reg.just_pressed(keys, id));
    }
    !*in_chord && IDS.iter().any(|id| reg.pressed_any_modifier(keys, id))
}

/// The pedals and the steering wheel of a bus. The service brake and the steering take their keys
/// from the registry, the brake with its second key (the arrows by default); the throttle comes
/// from [`throttle_held`].
fn apply_pedals_and_steering(
    inputs: &mut VehicleInputs,
    config: &VehicleInputConfig,
    keyboard: &ButtonInput<KeyCode>,
    reg: &ActionKeys,
    throttle_pressed: bool,
    dt: f32,
) {
    let current_throttle = inputs.throttle();
    if throttle_pressed {
        inputs.set_throttle((current_throttle + config.throttle_rate * dt).min(1.0));
    } else {
        inputs.set_throttle((current_throttle - config.throttle_rate * 2.5 * dt).max(0.0));
    }

    let brake_pressed = reg.pressed_any_modifier(keyboard, "brake")
        || reg.pressed_any_modifier(keyboard, "brake_alt");
    let current_brake = inputs.service_brake();
    if brake_pressed {
        inputs.set_service_brake((current_brake + config.brake_rate * dt).min(1.0));
    } else {
        inputs.set_service_brake((current_brake - config.brake_rate * 2.5 * dt).max(0.0));
    }

    let steer_left = reg.pressed_any_modifier(keyboard, "steer_left");
    let steer_right = reg.pressed_any_modifier(keyboard, "steer_right");
    let current_steer = inputs.steering();
    if steer_left && !steer_right {
        inputs.set_steering((current_steer - config.steering_rate * dt).max(-1.0));
    } else if steer_right && !steer_left {
        inputs.set_steering((current_steer + config.steering_rate * dt).min(1.0));
    } else if current_steer > 0.0 {
        inputs.set_steering((current_steer - config.steering_return_rate * dt).max(0.0));
    } else if current_steer < 0.0 {
        inputs.set_steering((current_steer + config.steering_return_rate * dt).min(0.0));
    }
}

/// The gear selector: the `gear_drive`, `gear_neutral` and `gear_reverse` actions (D, N and R).
fn apply_gear_keys(inputs: &mut VehicleInputs, keyboard: &ButtonInput<KeyCode>, reg: &ActionKeys) {
    if reg.just_pressed_any_modifier(keyboard, "gear_drive") {
        inputs.set_gear(GearPosition::Drive);
    } else if reg.just_pressed_any_modifier(keyboard, "gear_neutral") {
        inputs.set_gear(GearPosition::Neutral);
    } else if reg.just_pressed_any_modifier(keyboard, "gear_reverse") {
        inputs.set_gear(GearPosition::Reverse);
    }
}
