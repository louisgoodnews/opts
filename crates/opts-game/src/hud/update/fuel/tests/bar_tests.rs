//! Unit tests `bar_tests` of the parent module.

use super::*;

#[test]
fn the_bar_follows_the_level_and_is_empty_without_a_readout() {
    assert_eq!(bar_percent(None), 0.0);
    let half = FuelHud {
        percent: 50.0,
        low: false,
    };
    assert_eq!(bar_percent(Some(half)), 50.0);
    let over = FuelHud {
        percent: 140.0,
        low: false,
    };
    assert_eq!(bar_percent(Some(over)), 100.0);
}
