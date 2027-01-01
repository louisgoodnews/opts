//! Unit tests of `opts-game/src/help/scroll.rs`.

use super::scrolled;

#[test]
fn the_offset_stays_inside_the_list() {
    assert_eq!(scrolled(0.0, -50.0, 300.0), 0.0);
    assert_eq!(scrolled(0.0, 120.0, 300.0), 120.0);
    assert_eq!(scrolled(280.0, 120.0, 300.0), 300.0);
    // A list that fits does not scroll.
    assert_eq!(scrolled(0.0, 100.0, 0.0), 0.0);
    assert_eq!(scrolled(10.0, 5.0, -3.0), 0.0);
}
