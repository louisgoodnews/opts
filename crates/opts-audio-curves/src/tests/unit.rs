//! Unit tests of `opts-audio-curves/src/lib.rs`.

use super::*;

#[test]
fn the_gain_is_one_inside_zero_outside_and_falls_in_between() {
    let d = Distance::new(5.0, 100.0);
    assert_eq!(d.gain(0.0), 1.0);
    assert_eq!(d.gain(5.0), 1.0);
    assert_eq!(d.gain(100.0), 0.0);
    assert_eq!(d.gain(500.0), 0.0);
    let near = d.gain(10.0);
    let far = d.gain(50.0);
    assert!(near < 1.0 && far < near && far > 0.0, "{near} {far}");
    // Inverse distance law between reference and the fade zone: 5 / 10 = 0.5.
    assert!((near - 0.5).abs() < 1e-5);
}

#[test]
fn the_gain_never_rises_with_distance_and_ends_smoothly() {
    let d = Distance::new(3.0, 80.0);
    let mut last = 1.0;
    for i in 0..=800 {
        let g = d.gain(i as f32 * 0.1);
        assert!(
            g <= last + 1e-6,
            "rose at {} m: {g} after {last}",
            i as f32 * 0.1
        );
        last = g;
    }
    // No step at the edge: just inside the range the gain is already tiny.
    assert!(d.gain(79.9) < 0.01);
}

#[test]
fn a_steeper_rolloff_is_quieter() {
    let mut a = Distance::new(5.0, 200.0);
    let mut b = a;
    a.rolloff = 1.0;
    b.rolloff = 2.0;
    assert!(b.gain(40.0) < a.gain(40.0));
}

#[test]
fn unit_conversions() {
    assert!((db_to_gain(-6.0) - 0.501).abs() < 0.01);
    assert_eq!(db_to_gain(0.0), 1.0);
    assert!((semitones_to_speed(12.0) - 2.0).abs() < 1e-6);
    assert!((semitones_to_speed(-12.0) - 0.5).abs() < 1e-6);
    assert_eq!(percent_to_gain(100.0), 1.0);
    assert_eq!(percent_to_gain(0.0), 0.0);
    assert!((percent_to_gain(50.0) - 0.25).abs() < 1e-6);
    assert_eq!(percent_to_gain(250.0), 1.0);
}
