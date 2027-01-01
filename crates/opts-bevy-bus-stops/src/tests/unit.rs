//! Unit tests of `opts-bevy-bus-stops/src/lib.rs`.

use super::*;

#[test]
fn passengers_wait_on_the_right_of_the_road_beside_the_stop() {
    // Heading north (-Z in Bevy): right is +X.
    let t = Transform::from_xyz(10.0, 0.0, 20.0);
    for slot in 0..12 {
        let p = BusStopMarker::waiting_area(&t, slot);
        assert!(p.x > 10.0 + 1.9, "right of the road: {p:?}");
        assert!((p.z - 20.0).abs() <= WAITING_HALF_LENGTH_M + 1e-3);
    }
    // Turned half way round the kerb side turns with it.
    let back = Transform::from_xyz(10.0, 0.0, 20.0)
        .with_rotation(Quat::from_rotation_y(std::f32::consts::PI));
    assert!(BusStopMarker::waiting_area(&back, 0).x < 10.0 - 1.9);
}

#[test]
fn the_nearest_stop_within_range_is_found() {
    let a = Transform::from_xyz(0.0, 0.0, 0.0);
    let b = Transform::from_xyz(30.0, 0.0, 0.0);
    let stops = [
        (Entity::from_raw_u32(1).expect("e"), &a),
        (Entity::from_raw_u32(2).expect("e"), &b),
    ];
    let (e, d) = nearest_stop(stops, Vec3::new(27.0, 0.0, 1.0), 10.0).expect("near");
    assert_eq!(e, Entity::from_raw_u32(2).expect("e"));
    assert!(d < 4.0);
    assert!(nearest_stop(stops, Vec3::new(100.0, 0.0, 0.0), 10.0).is_none());
}
