//! Unit tests of `opts-cli/src/exit.rs`.

use super::*;

#[test]
fn codes_are_the_documented_ones() {
    assert_eq!(
        [SUCCESS, FAILURE, USAGE, CONNECTION, PROTOCOL],
        [0, 1, 2, 3, 4]
    );
}
