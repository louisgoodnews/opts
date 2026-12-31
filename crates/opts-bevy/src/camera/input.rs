//! Number-key mode switching, availability tracking and Shift+Space reset.

use bevy::input::ButtonInput;
use bevy::math::EulerRot;
use bevy::prelude::*;

use crate::camera::mode::vehicle_views::step_sub_camera;
use crate::camera::state::{CameraAvailability, CameraMode, CameraState};
use crate::human::PlayerHead;
use crate::vehicle::BusVehicle;
use crate::vehicle_sim::{PlayerVehicle, VehicleCameraMode, VehicleCameraRig};

/// The camera actions of the registry and the mode each selects (the keys 1 to 5 by default).
const MODE_ACTIONS: [(&str, CameraMode); 5] = [
    ("camera_ego", CameraMode::Ego),
    ("camera_cockpit", CameraMode::Cockpit),
    ("camera_external", CameraMode::External),
    ("camera_passenger", CameraMode::Passenger),
    ("camera_free", CameraMode::FreeRoam),
];

/// Refreshes which modes can be entered. Modes without a backing implementation stay unavailable.
pub fn update_camera_availability(
    vehicles: Query<&BusVehicle, With<PlayerVehicle>>,
    humans: Query<(), With<PlayerHead>>,
    mut avail: ResMut<CameraAvailability>,
) {
    let bus = vehicles.single().ok();
    let new = CameraAvailability {
        ego: !humans.is_empty(),
        cockpit: bus.is_some_and(|b| b.driver_camera_count() > 0),
        external: bus.is_some(),
        passenger: bus.is_some_and(|b| b.pax_camera_count() > 0),
    };
    if *avail != new {
        *avail = new;
    }
}

/// Records the camera pose as the free-roam spawn and seeds yaw/pitch from it.
fn enter_free_roam(state: &mut CameraState, camera: &Transform) {
    let (yaw, pitch, _) = camera.rotation.to_euler(EulerRot::YXZ);
    state.free_roam_spawn = camera.translation;
    state.free_roam_spawn_yaw = yaw;
    state.free_roam_spawn_pitch = pitch;
    state.free_roam_yaw = yaw;
    state.free_roam_pitch = pitch;
    tracing::debug!(position = ?camera.translation, "entered free roam");
}

/// Handles 0 (previous mode) and 1–5 (select mode), honouring availability.
pub fn handle_camera_key_input(
    keys: Res<ButtonInput<KeyCode>>,
    action_keys: Option<Res<crate::action_keys::ActionKeys>>,
    avail: Res<CameraAvailability>,
    mut state: ResMut<CameraState>,
    camera: Query<&Transform, With<crate::MainCamera>>,
    vehicle: Query<&BusVehicle, With<PlayerVehicle>>,
    mut warned: Local<[bool; 2]>,
) {
    let reg = crate::action_keys::resolve(&action_keys);
    let mut requested = None;
    let mut trigger = "camera_previous";
    if reg.just_pressed(&keys, "camera_previous") {
        requested = Some(state.previous_mode);
    }
    for (id, mode) in MODE_ACTIONS {
        if reg.just_pressed(&keys, id) {
            requested = Some(mode);
            trigger = id;
        }
    }
    if let Ok(bus) = vehicle.single() {
        let steps = i32::from(reg.just_pressed(&keys, "camera_view_next"))
            - i32::from(reg.just_pressed(&keys, "camera_view_prev"));
        if steps != 0 {
            step_sub_camera(&mut state, bus, steps);
        }
    }
    let Some(mode) = requested else { return };
    let std_index = vehicle.single().ok().map(|b| b.std_camera_index);

    if !avail.allows(mode) {
        match mode {
            CameraMode::Ego if !warned[0] => {
                warned[0] = true;
                tracing::warn!("key 1 ego perspective is unavailable: no player human is loaded");
            }
            CameraMode::Passenger if !warned[1] => {
                warned[1] = true;
                tracing::warn!("key 4 passenger views are unavailable: not implemented yet");
            }
            _ => tracing::debug!(
                ?mode,
                "camera mode unavailable; staying in {:?}",
                state.mode
            ),
        }
        return;
    }

    let from = state.mode;
    state.switch_to(mode);
    if mode == CameraMode::Cockpit {
        // Default view: `[set_camera_std]` of the vehicle, else the first driver camera.
        state.sub_camera_index = std_index.unwrap_or(0);
    }
    if mode == CameraMode::FreeRoam && from != mode {
        if let Ok(tf) = camera.single() {
            enter_free_roam(&mut state, tf);
        }
    }
    tracing::debug!(from = ?from, to = ?state.mode, previous = ?state.previous_mode, key = ?trigger, "camera mode changed");
}

/// Mirrors Cockpit/External onto the vehicle camera rig that currently implements them.
pub fn sync_vehicle_rig_mode(state: Res<CameraState>, mut rigs: Query<&mut VehicleCameraRig>) {
    if !state.is_changed() {
        return;
    }
    let target = match state.mode {
        CameraMode::Cockpit => VehicleCameraMode::InteriorCockpit,
        CameraMode::External => VehicleCameraMode::ExteriorChase,
        _ => return,
    };
    for mut rig in &mut rigs {
        if rig.mode != target {
            rig.mode = target;
        }
    }
}

/// Shift+Space: resets the current view to its default without changing mode, `previous_mode` or
/// the sub camera (see [`crate::camera::reset`]).
pub fn handle_camera_reset_input(
    keys: Res<ButtonInput<KeyCode>>,
    action_keys: Option<Res<crate::action_keys::ActionKeys>>,
    mut state: ResMut<CameraState>,
    mut viewpoint: ResMut<crate::camera::viewpoint::ViewpointState>,
    mut camera: Query<&mut Transform, With<crate::MainCamera>>,
) {
    if !crate::action_keys::resolve(&action_keys).just_pressed(&keys, "camera_reset") {
        return;
    }
    let mut tf = camera.single_mut().ok();
    crate::camera::reset::reset_view(&mut state, tf.as_deref_mut(), &mut viewpoint);
}
