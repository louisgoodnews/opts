//! Shift+Space and `camera.reset`: every view has a default, and the reset returns the *current*
//! view to it (R-33).
//!
//! | View | Default |
//! | :--- | :--- |
//! | Free roam (5) | the pose recorded when the view was entered, speed 5 m/s |
//! | External (3) | yaw 0, pitch −15°, zoom 14 m, no pan |
//! | Ego (1) | looking along the head's forward direction |
//! | Cockpit (2) | the sub camera in use, look angles 0, zoom ×1, the **stored viewpoint** of the vehicle (or the vehicle's own view); an open editor is cancelled |
//! | Passenger (4) | the sub camera in use, look angles 0 |
//!
//! The reset never changes the mode, `previous_mode` or the sub camera.

use bevy::math::{Quat, Vec3};
use bevy::prelude::Transform;

use crate::camera::state::{CameraMode, CameraState, FREE_ROAM_MIN_SPEED};
use crate::camera::viewpoint::ViewpointState;

/// What was reset (the protocol answers with it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewReset {
    /// The view that was reset.
    pub mode: CameraMode,
    /// The sub camera it was reset in (cockpit and passenger), else 0.
    pub sub_camera: usize,
}

/// Resets the current view of `state` to its default. `camera` is the scene camera's transform
/// (free roam moves it back to the recorded pose).
pub fn reset_view(
    state: &mut CameraState,
    camera: Option<&mut Transform>,
    viewpoint: &mut ViewpointState,
) -> ViewReset {
    match state.mode {
        CameraMode::FreeRoam => {
            state.free_roam_yaw = state.free_roam_spawn_yaw;
            state.free_roam_pitch = state.free_roam_spawn_pitch;
            state.free_roam_speed = FREE_ROAM_MIN_SPEED;
            if let Some(tf) = camera {
                tf.translation = state.free_roam_spawn;
                tf.rotation = Quat::from_euler(
                    bevy::math::EulerRot::YXZ,
                    state.free_roam_yaw,
                    state.free_roam_pitch,
                    0.0,
                );
            }
        }
        CameraMode::External => {
            state.external_yaw = 0.0;
            state.external_pitch = -15.0_f32.to_radians();
            state.external_zoom = state.external_home_zoom;
            state.pan_offset = Vec3::ZERO;
        }
        CameraMode::Ego => {
            state.ego_yaw = 0.0;
            state.ego_pitch = 0.0;
        }
        CameraMode::Cockpit => {
            state.view_yaw = 0.0;
            state.view_pitch = 0.0;
            state.cockpit_zoom = 1.0;
            // Back to the stored viewpoint (or the vehicle's own): a draft is thrown away.
            viewpoint.cancel();
            viewpoint.active = viewpoint.committed;
        }
        CameraMode::Passenger => {
            state.view_yaw = 0.0;
            state.view_pitch = 0.0;
        }
    }
    tracing::debug!(mode = ?state.mode, sub = state.sub_camera_index, "view reset to its default");
    ViewReset {
        mode: state.mode,
        sub_camera: state.sub_camera_index,
    }
}

#[cfg(test)]
#[path = "reset/tests/unit.rs"]
mod tests;
