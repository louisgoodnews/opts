//! Unit tests of `opts-bevy/src/camera/mode/free_roam.rs`.

use super::*;

#[test]
fn movement_is_camera_relative() {
    let facing_east = free_roam_rotation(-std::f32::consts::FRAC_PI_2, 0.0);
    let d = movement_direction(facing_east, 1.0, 0.0, 0.0);
    assert!(
        (d - Vec3::X).length() < 1e-5,
        "W moves along the look direction, got {d:?}"
    );
    let up = movement_direction(Quat::IDENTITY, 0.0, 0.0, 1.0);
    assert_eq!(up, Vec3::Y);
    assert_eq!(
        movement_direction(Quat::IDENTITY, 0.0, 0.0, 0.0),
        Vec3::ZERO
    );
}
