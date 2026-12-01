//! Unit tests of the electrics breakdown model (M-0157): the default mode, the failure state, the
//! repair and the seeded distance.

use super::*;

#[test]
fn the_default_mode_is_off_and_unknown_values_read_as_off() {
    assert_eq!(BreakdownMode::default(), BreakdownMode::Off);
    assert!(!BreakdownMode::default().is_on());
    assert_eq!(BreakdownMode::parse("garbage"), BreakdownMode::Off);
    assert_eq!(BreakdownMode::parse(""), BreakdownMode::Off);
    assert_eq!(BreakdownMode::parse(" On "), BreakdownMode::On);
    assert_eq!(BreakdownMode::On.key(), "on");
}

#[test]
fn a_new_vehicle_is_healthy_with_a_distance_to_the_fault() {
    let fault = ElectricsFault::new(7);
    assert!(!fault.is_failed());
    assert_eq!(fault.flag(), 0.0);
    assert!(fault.distance_left_m() > 0.0);
    assert!(fault.distance_left_m() < 2.0 * MEAN_DISTANCE_M);
}

#[test]
fn driving_past_the_drawn_distance_is_the_failure_state() {
    let mut fault = ElectricsFault::new(11);
    let left = fault.distance_left_m();
    assert!(!fault.advance(left * 0.5), "half the distance is no fault");
    assert!(!fault.is_failed());
    assert!(fault.advance(left), "the rest of it brings the fault");
    assert!(fault.is_failed());
    assert_eq!(fault.flag(), 1.0, "the flag the scripts read is set");
    assert_eq!(fault.distance_left_m(), 0.0);
}

#[test]
fn while_the_electrics_are_down_the_distance_does_not_count() {
    let mut fault = ElectricsFault::new(3);
    fault.advance(f32::MAX);
    assert!(fault.is_failed());
    assert!(!fault.advance(1_000.0), "no second fault while one stands");
    assert!(fault.is_failed());
}

#[test]
fn repair_clears_the_failure_and_draws_a_new_distance() {
    let mut fault = ElectricsFault::new(5);
    fault.advance(f32::MAX);
    fault.repair();
    assert!(!fault.is_failed(), "repair clears the failure");
    assert_eq!(fault.flag(), 0.0, "the flag is clear again");
    assert!(fault.distance_left_m() > 0.0, "the next fault is ahead");
}

#[test]
fn repair_of_a_healthy_vehicle_changes_nothing() {
    let mut fault = ElectricsFault::new(9);
    let before = fault.clone();
    fault.repair();
    assert_eq!(fault, before);
}

#[test]
fn the_same_seed_gives_the_same_fault_distance() {
    let a = ElectricsFault::new(42);
    let b = ElectricsFault::new(42);
    let c = ElectricsFault::new(43);
    assert_eq!(a, b, "replays agree");
    assert_ne!(a.distance_left_m(), c.distance_left_m());
}

#[test]
fn a_zero_or_negative_distance_and_nan_are_no_driving() {
    let mut fault = ElectricsFault::new(1);
    let before = fault.clone();
    assert!(!fault.advance(0.0));
    assert!(!fault.advance(-5.0));
    assert!(!fault.advance(f32::NAN));
    assert_eq!(fault, before);
}
