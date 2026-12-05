//! Unit tests for `super` (`height.rs`): the linear and the Hermite height profile.

use super::*;

const EPS: f64 = 1e-9;

#[test]
fn flat_profile_stays_at_zero() {
    assert!(spline_height_offset(0.0, 0.0, None, 37.0, 100.0).abs() < EPS);
}

#[test]
fn constant_gradient_rises_linearly() {
    // gradient 0.1 over 100 m: 5 m after 50 m.
    let h = spline_height_offset(0.1, 0.1, None, 50.0, 100.0);
    assert!((h - 5.0).abs() < EPS, "got {h}");
}

#[test]
fn changing_gradient_follows_the_quadratic() {
    // gradient 0 at the start, 0.2 at the end over 100 m: height = 0.2 * s^2 / 200 at s = 100.
    let h = spline_height_offset(0.0, 0.2, None, 100.0, 100.0);
    assert!((h - 10.0).abs() < EPS, "got {h}");
}

#[test]
fn distance_is_clamped_to_the_spline() {
    let end = spline_height_offset(0.1, 0.1, None, 100.0, 100.0);
    let past = spline_height_offset(0.1, 0.1, None, 250.0, 100.0);
    let before = spline_height_offset(0.1, 0.1, None, -5.0, 100.0);
    assert!((past - end).abs() < EPS);
    assert!(before.abs() < EPS);
}

#[test]
fn hermite_ramp_hits_zero_and_rise() {
    let rise = Some(4.0);
    let start = spline_height_offset(0.0, 0.0, rise, 0.0, 80.0);
    let end = spline_height_offset(0.0, 0.0, rise, 80.0, 80.0);
    assert!(start.abs() < EPS, "start {start}");
    assert!((end - 4.0).abs() < EPS, "end {end}");
}

#[test]
fn hermite_ramp_is_symmetric_with_flat_ends() {
    // With zero end gradients the ramp is the smoothstep: half the rise at the middle.
    let mid = spline_height_offset(0.0, 0.0, Some(4.0), 40.0, 80.0);
    assert!((mid - 2.0).abs() < EPS, "mid {mid}");
}

#[test]
fn zero_length_does_not_divide_by_zero() {
    let h = spline_height_offset(0.1, 0.1, None, 0.0, 0.0);
    assert!(h.is_finite());
}
