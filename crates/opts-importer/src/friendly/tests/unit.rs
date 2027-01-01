//! Unit tests of `opts-importer/src/friendly.rs`.

use super::friendly_name;

#[test]
fn the_first_parameter_of_the_block_is_the_name() {
    assert_eq!(
        friendly_name(b"[friendlyname]\nAnna Schmidt\n").as_deref(),
        Some("Anna Schmidt")
    );
}

#[test]
fn the_keyword_matches_ignoring_ascii_case() {
    assert_eq!(
        friendly_name(b"[FriendlyName]\nBob\n").as_deref(),
        Some("Bob")
    );
}

#[test]
fn surrounding_whitespace_is_trimmed() {
    assert_eq!(
        friendly_name(b"[friendlyname]\n   Carla   \n").as_deref(),
        Some("Carla")
    );
}

#[test]
fn a_blank_name_and_a_missing_block_give_none() {
    assert_eq!(friendly_name(b"[friendlyname]\n   \n"), None);
    assert_eq!(friendly_name(b"[friendlyname]\n"), None);
    assert_eq!(friendly_name(b"[mass]\n9.0\n"), None);
    assert_eq!(friendly_name(b""), None);
}

#[test]
fn the_first_matching_block_wins() {
    assert_eq!(
        friendly_name(b"[friendlyname]\nFirst\n[friendlyname]\nSecond\n").as_deref(),
        Some("First")
    );
}
