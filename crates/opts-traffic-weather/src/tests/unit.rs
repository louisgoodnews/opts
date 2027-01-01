//! Unit tests of `opts-traffic-weather/src/lib.rs`.

use super::*;

#[test]
fn dry_road_and_clear_air_leave_the_parameters_alone() {
    let base = IdmParams::default();
    assert_eq!(weather_adjusted(&base, 1.0, f64::INFINITY), base);
}

#[test]
fn snow_lowers_the_desired_speed_by_more_than_ten_percent() {
    let base = IdmParams::default();
    let snow = grip_adjusted(&base, 0.25 / 0.85);
    assert!(
        snow.desired_speed <= 0.9 * base.desired_speed,
        "{}",
        snow.desired_speed
    );
    assert!(snow.max_decel < base.max_decel);
}

#[test]
fn low_grip_lengthens_the_headway() {
    let base = IdmParams::default();
    let snow = grip_adjusted(&base, 0.3);
    assert!(snow.time_headway > base.time_headway);
    assert!((snow.time_headway - base.time_headway / 0.3_f64.sqrt()).abs() < 1e-9);
}

#[test]
fn grip_is_clamped_to_the_minimum_and_the_dry_road() {
    let base = IdmParams::default();
    assert_eq!(grip_adjusted(&base, 2.0), grip_adjusted(&base, 1.0));
    let floor = grip_adjusted(&base, 0.0);
    assert!(floor.max_decel > 0.0 && floor.desired_speed > 0.0);
    assert_eq!(floor, grip_adjusted(&base, MIN_GRIP));
}

#[test]
fn fog_headway_rises_with_falling_visibility_and_is_capped() {
    assert_eq!(fog_headway_factor(1000.0), 1.0);
    assert_eq!(fog_headway_factor(VISIBILITY_REF_M), 1.0);
    let at_150 = fog_headway_factor(150.0);
    let at_100 = fog_headway_factor(100.0);
    assert!(at_150 > 1.0 && at_100 > at_150);
    assert_eq!(fog_headway_factor(1.0), MAX_FOG_HEADWAY_FACTOR);
    assert_eq!(fog_headway_factor(0.0), MAX_FOG_HEADWAY_FACTOR);
    assert_eq!(fog_headway_factor(f64::INFINITY), 1.0);
}

#[test]
fn fog_scales_the_following_distance_of_the_driver() {
    let base = IdmParams::default();
    let fog = weather_adjusted(&base, 1.0, 100.0);
    assert!(fog.desired_gap(10.0, 0.0) > base.desired_gap(10.0, 0.0));
}

#[test]
fn the_hint_threshold_is_one_hundred_metres() {
    assert!(is_low_visibility(99.0));
    assert!(!is_low_visibility(100.0));
}
