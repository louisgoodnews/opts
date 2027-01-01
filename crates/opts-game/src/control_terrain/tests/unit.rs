//! Unit tests of `opts-game/src/control_terrain.rs`.

use super::grade_percent;

#[test]
fn a_rise_of_two_metres_over_forty_is_five_percent_uphill() {
    // 10 m behind, 12 m ahead, 20 m each side: 2 m over 40 m.
    let g = grade_percent(Some(10.0), Some(12.0), 20.0).expect("both ends are ground");
    assert!((g - 5.0).abs() < 1e-4, "grade {g}");
}

#[test]
fn a_missing_end_gives_no_grade() {
    assert_eq!(grade_percent(None, Some(12.0), 20.0), None);
    assert_eq!(grade_percent(Some(10.0), None, 20.0), None);
}
