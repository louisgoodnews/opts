//! Unit tests of `opts-bevy/src/camera/hud.rs`.

use super::*;

#[test]
fn hint_shows_sub_camera_index() {
    let s = CameraState {
        mode: CameraMode::Passenger,
        sub_camera_index: 1,
        ..CameraState::default()
    };
    let avail = CameraAvailability {
        passenger: true,
        ..CameraAvailability::default()
    };
    assert!(camera_hint_text(&s, &avail, 7).contains("*[4] Pax [2/7]*"));
}

#[test]
fn hint_marks_active_unavailable_and_speed() {
    let s = CameraState {
        free_roam_speed: 22.5,
        ..CameraState::default()
    };
    let t = camera_hint_text(&s, &CameraAvailability::default(), 0);
    assert!(t.contains("*[5] Free  22.5 m/s*"));
    assert!(t.contains("([1] Ego)") && t.contains("([2] Cockpit)"));
    assert!(t.contains("[Shift+Space] Reset"));
}
