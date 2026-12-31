//! Tests: consist_chase_tests.

use super::consist_chase::consist_chase_distance;

#[test]
fn a_solo_bus_keeps_its_distance() {
    // A 12 m bus: 1.3 x its length, as before the consist was counted.
    let d = consist_chase_distance(12.0, 0.0);
    assert!((d - 15.6).abs() < 1e-4, "solo distance {d}");
}

#[test]
fn the_distance_covers_the_whole_consist() {
    // A 12 m head and a 12 m trailer: the distance follows the 24 m consist.
    let d = consist_chase_distance(12.0, 12.0);
    assert!((d - 31.2).abs() < 1e-4, "consist distance {d}");
    assert!(d > 24.0, "the consist must fit: distance {d}");
}

#[test]
fn a_negative_trailer_length_adds_nothing() {
    assert!((consist_chase_distance(12.0, -3.0) - 15.6).abs() < 1e-4);
}
