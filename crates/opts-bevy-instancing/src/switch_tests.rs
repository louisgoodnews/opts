//! The per-load switches of the pool and the merger (OPTS-183).

use super::*;

#[test]
fn the_merge_path_is_not_taken_while_the_switches_are_off() {
    // The environment variable would override the switches.
    if mode() != InstancingMode::Off {
        return;
    }
    let (mut pool, mut merger) = (AssetPool::default(), StaticMerger::default());
    assert!(!merger.active() && !pool.shares());
    merger.set_enabled(true);
    pool.set_sharing(true);
    assert!(merger.active() && pool.shares());
    merger.set_enabled(false);
    pool.set_sharing(false);
    assert!(!merger.active() && !pool.shares());
}
