//! Unit tests of `opts-game/src/control_traffic.rs`.

use super::*;

#[test]
fn an_absent_whole_number_is_none() {
    assert_eq!(int_param(&json!({}), "limit", 1, 5).ok(), Some(None));
}

#[test]
fn a_whole_number_in_range_is_taken() {
    assert_eq!(
        int_param(&json!({"limit": 5}), "limit", 1, 5).ok(),
        Some(Some(5))
    );
    assert_eq!(
        int_param(&json!({"baseline": 0}), "baseline", 0, 9).ok(),
        Some(Some(0))
    );
}

#[test]
fn a_number_outside_the_range_or_not_whole_is_refused() {
    for bad in [
        json!({"limit": 0}),
        json!({"limit": 6}),
        json!({"limit": 1.5}),
        json!({"limit": "3"}),
        json!({"limit": -1}),
    ] {
        let err = int_param(&bad, "limit", 1, 5).expect_err("refused");
        assert_eq!(err.code, code::INVALID_PARAMS);
    }
}
