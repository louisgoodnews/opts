//! Unit tests of `opts-bevy-bus-stops/src/depot.rs`.

use super::*;

#[test]
fn a_depot_place_is_its_ground_position() {
    let places = [
        Transform::from_xyz(10.0, 3.5, 20.0),
        Transform::from_xyz(-4.0, 0.0, 7.0),
    ];
    assert_eq!(
        ground_positions(&places),
        vec![Vec2::new(10.0, 20.0), Vec2::new(-4.0, 7.0)]
    );
}
