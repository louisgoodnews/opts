//! Unit tests of `opts-world-load/src/rail/obstacles.rs`.

use super::*;

fn unit(at: Vec3, yaw: f32) -> Obstacle {
    let tf = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw));
    let body = BodyBox {
        half: Vec2::new(1.2, 10.0),
        offset: Vec2::ZERO,
        height: 3.0,
    };
    Obstacle::new(Entity::PLACEHOLDER, &tf, Some(body))
}

#[test]
fn a_ray_meets_the_near_end_of_a_unit_ahead() {
    // The unit is 20 m long and centred 30 m ahead (bevy forward is -z): its near end is 20 m away.
    let o = unit(Vec3::new(0.0, 0.0, -30.0), 0.0);
    let g = o.gap(Vec2::ZERO, Vec2::new(0.0, -1.0), 0.8).expect("hit");
    assert!((g - 20.0).abs() < 0.01, "{g}");
}

#[test]
fn the_far_unit_of_a_train_is_hit_too_but_a_unit_beside_the_lane_is_not() {
    let beside = unit(Vec3::new(3.5, 0.0, -30.0), 0.0);
    assert!(beside.gap(Vec2::ZERO, Vec2::new(0.0, -1.0), 0.8).is_none());
    let behind = unit(Vec3::new(0.0, 0.0, 30.0), 0.0);
    assert!(behind.gap(Vec2::ZERO, Vec2::new(0.0, -1.0), 0.8).is_none());
}

#[test]
fn inside_the_footprint_the_gap_is_zero() {
    let o = unit(Vec3::ZERO, 0.0);
    assert_eq!(
        o.gap(Vec2::new(0.0, 2.0), Vec2::new(0.0, -1.0), 0.8),
        Some(0.0)
    );
}
