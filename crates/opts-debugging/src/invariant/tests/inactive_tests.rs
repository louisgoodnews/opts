//! Unit tests `inactive_tests` of the parent module.

use std::cell::Cell;

/// Runs only in a release build without the feature: `cargo test --release -p opts-debugging`.
#[test]
fn a_disabled_invariant_neither_evaluates_nor_panics() {
    let evaluated = Cell::new(false);
    let touch = || {
        evaluated.set(true);
        false
    };
    crate::invariant!(touch(), "never checked");
    crate::invariant_eq!(touch(), true, "never checked");
    crate::invariant_ne!(touch(), false, "never checked");
    assert!(
        !evaluated.get(),
        "a disabled invariant evaluated its operands"
    );
}
