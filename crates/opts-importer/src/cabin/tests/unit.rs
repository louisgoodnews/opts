//! Unit tests of `opts-importer/src/cabin.rs`.

use super::has_drivpos;

#[test]
fn a_cabin_with_a_drivpos_block_has_one_whatever_the_case() {
    assert!(has_drivpos(b"[passpos]\n1\n[DrivPos]\n1\n"));
}

#[test]
fn a_cabin_without_a_drivpos_block_has_none() {
    assert!(!has_drivpos(b"[passpos]\n1\n"));
    assert!(!has_drivpos(b""));
}
