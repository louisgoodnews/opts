//! Unit tests of `opts-bevy/src/camera/reset.rs`.

use super::*;
use crate::camera::viewpoint::Viewpoint;

fn state(mode: CameraMode) -> CameraState {
    CameraState {
        mode,
        sub_camera_index: 3,
        ..CameraState::default()
    }
}

#[test]
fn free_roam_returns_to_the_recorded_pose() {
    let mut s = state(CameraMode::FreeRoam);
    s.free_roam_spawn = Vec3::new(1.0, 2.0, 3.0);
    s.free_roam_spawn_yaw = 0.5;
    s.free_roam_spawn_pitch = -0.1;
    s.free_roam_yaw = 2.0;
    s.free_roam_speed = 90.0;
    let mut tf = Transform::from_xyz(50.0, 50.0, 50.0);
    let r = reset_view(&mut s, Some(&mut tf), &mut ViewpointState::default());
    assert_eq!(tf.translation, Vec3::new(1.0, 2.0, 3.0));
    assert_eq!((s.free_roam_yaw, s.free_roam_pitch), (0.5, -0.1));
    assert_eq!(s.free_roam_speed, FREE_ROAM_MIN_SPEED);
    assert_eq!(r.mode, CameraMode::FreeRoam);
}

#[test]
fn external_returns_to_the_orbit_defaults() {
    let mut s = state(CameraMode::External);
    s.external_yaw = 1.0;
    s.external_pitch = 0.9;
    s.external_zoom = 30.0;
    s.pan_offset = Vec3::ONE;
    reset_view(&mut s, None, &mut ViewpointState::default());
    assert_eq!(s.external_yaw, 0.0);
    assert!((s.external_pitch + 15f32.to_radians()).abs() < 1e-6);
    assert_eq!((s.external_zoom, s.pan_offset), (14.0, Vec3::ZERO));
}

#[test]
fn ego_looks_forward_again() {
    let mut s = state(CameraMode::Ego);
    s.ego_yaw = 1.0;
    s.ego_pitch = -0.5;
    reset_view(&mut s, None, &mut ViewpointState::default());
    assert_eq!((s.ego_yaw, s.ego_pitch), (0.0, 0.0));
}

#[test]
fn cockpit_keeps_its_sub_camera_and_returns_to_the_stored_viewpoint() {
    let mut s = state(CameraMode::Cockpit);
    s.view_yaw = 1.0;
    s.view_pitch = 0.5;
    let stored = Viewpoint {
        y: 0.05,
        ..Viewpoint::default()
    };
    let mut vp = ViewpointState {
        committed: stored,
        active: stored,
        ..ViewpointState::default()
    };
    vp.open();
    vp.adjust(crate::camera::viewpoint::ViewpointRow::X, 9.0);
    let r = reset_view(&mut s, None, &mut vp);
    assert_eq!((s.view_yaw, s.view_pitch), (0.0, 0.0));
    assert_eq!(s.sub_camera_index, 3, "the sub camera stays");
    assert_eq!(r.sub_camera, 3);
    assert!(!vp.editing, "an open editor is cancelled");
    assert_eq!(
        vp.active, stored,
        "the draft is gone, the stored viewpoint stays"
    );
}

#[test]
fn passenger_keeps_its_sub_camera() {
    let mut s = state(CameraMode::Passenger);
    s.view_yaw = -1.0;
    reset_view(&mut s, None, &mut ViewpointState::default());
    assert_eq!((s.view_yaw, s.sub_camera_index), (0.0, 3));
}
