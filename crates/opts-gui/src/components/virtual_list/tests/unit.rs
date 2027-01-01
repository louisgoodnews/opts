//! Unit tests of `opts-gui/src/components/virtual_list.rs`.

use super::*;

fn geo(n: usize) -> ListGeometry {
    ListGeometry {
        row_height: 40.0,
        item_count: n,
        overscan: 2,
    }
}

#[test]
fn only_visible_rows_plus_overscan_exist() {
    let g = geo(956);
    let r = g.visible_range(0.0, 400.0);
    assert_eq!(r, 0..12);
    let r = g.visible_range(4000.0, 400.0);
    assert_eq!(r, 98..112);
    assert!(r.len() < 20, "956 items must not materialise 956 rows");
}

#[test]
fn offset_is_clamped_and_empty_lists_are_empty() {
    let g = geo(10);
    assert_eq!(g.visible_range(1.0e6, 100.0), 5..10);
    assert_eq!(geo(0).visible_range(0.0, 100.0), 0..0);
    assert_eq!(g.visible_range(0.0, 0.0), 0..0);
}

#[test]
fn reveal_moves_the_minimum() {
    let g = geo(100);
    assert_eq!(g.scroll_to_reveal(0, 200.0, 400.0), 0.0);
    assert_eq!(g.scroll_to_reveal(12, 0.0, 400.0), 120.0);
    assert_eq!(g.scroll_to_reveal(3, 0.0, 400.0), 0.0);
}
