//! Unit tests of `opts-world-load/src/prefetch_limit.rs`.

use super::prefetch_limit;

#[test]
fn the_limit_is_half_the_cores_clamped_to_two_and_eight() {
    assert_eq!(prefetch_limit(Some(1)), 2);
    assert_eq!(prefetch_limit(Some(2)), 2);
    assert_eq!(prefetch_limit(Some(4)), 2);
    assert_eq!(prefetch_limit(Some(8)), 4);
    assert_eq!(prefetch_limit(Some(16)), 8);
    assert_eq!(prefetch_limit(Some(64)), 8);
}

#[test]
fn an_unknown_core_count_gives_two() {
    assert_eq!(prefetch_limit(None), 2);
}
