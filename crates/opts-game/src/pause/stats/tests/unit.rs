//! Unit tests of `opts-game/src/pause/stats.rs`.

use super::*;

#[test]
fn steps_accumulate_duration_distance_and_top_speed() {
    let mut s = SessionStats::default();
    s.step(1.0, 10.0);
    s.step(2.0, -5.0);
    assert_eq!(s.duration_s, 3.0);
    assert_eq!(s.distance_m, 20.0);
    assert_eq!(s.max_speed_m_s, 10.0);
    assert!((s.max_speed_kmh() - 36.0).abs() < 1e-3);
    assert!(s.moved());
    assert!(!SessionStats::default().moved());
}

#[test]
fn problems_are_the_errors_since_the_start() {
    let s = SessionStats {
        errors_at_start: 3,
        errors_now: 5,
        ..Default::default()
    };
    assert_eq!(s.problems(), 2);
}

#[test]
fn durations_read_naturally() {
    assert_eq!(format_duration(65.0), "1:05");
    assert_eq!(format_duration(3725.0), "1:02:05");
    assert_eq!(format_duration(-3.0), "0:00");
}
