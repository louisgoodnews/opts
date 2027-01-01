//! Unit tests of `opts-bevy/src/scenery_runtime/lod.rs`.

use super::*;

#[test]
fn bands_are_exclusive_and_zero_is_the_stand_in() {
    let t = [0.15, 0.0];
    assert_eq!(select_band(t, 0.5), Some(0.15));
    assert_eq!(select_band(t, 0.15), Some(0.15));
    assert_eq!(select_band(t, 0.1), Some(0.0));
    assert_eq!(select_band(t, 0.0), Some(0.0));
    // A lone threshold: nothing below it.
    assert_eq!(select_band([0.3], 0.2), None);
    assert_eq!(select_band([0.3], 0.4), Some(0.3));
}

#[test]
fn screen_size_halves_with_twice_the_distance() {
    let fov = 60f32.to_radians();
    let near = screen_size(2.0, 10.0, fov);
    let far = screen_size(2.0, 20.0, fov);
    assert!((near / far - 2.0).abs() < 1e-4);
    // A 2 m radius at 10 m with a 60° view: 2 / (10 · tan 30°) ≈ 0.35.
    assert!((near - 0.346).abs() < 0.01, "{near}");
}
