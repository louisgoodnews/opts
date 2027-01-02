//! Unit tests for `super` (`path.rs`): components, the escape rule and the normalised form.

use super::*;

#[test]
fn both_separators_split_components() {
    assert_eq!(components("a\\b/c"), ["a", "b", "c"]);
}

#[test]
fn empty_and_dot_components_are_dropped() {
    assert_eq!(components("./a//./b/"), ["a", "b"]);
}

#[test]
fn whitespace_around_a_component_is_trimmed() {
    assert_eq!(components(" a \\ b "), ["a", "b"]);
}

#[test]
fn dotdot_removes_the_previous_component() {
    assert_eq!(components("a/b/../c"), ["a", "c"]);
}

#[test]
fn leading_dotdot_is_kept_as_an_escape() {
    assert_eq!(components("../a"), ["..", "a"]);
    assert_eq!(components("a/../../b"), ["..", "b"]);
}

#[test]
fn case_is_kept() {
    assert_eq!(
        components("Sceneryobjects/Foo.sco"),
        ["Sceneryobjects", "Foo.sco"]
    );
}

#[test]
fn a_climb_above_the_root_is_an_escape() {
    assert!(escapes("../secret.txt"));
    assert!(escapes("a/../../secret.txt"));
}

#[test]
fn a_path_that_stays_inside_is_not_an_escape() {
    assert!(!escapes("a/../b/c.sco"));
    assert!(!escapes("Sceneryobjects\\Foo\\Bar.sco"));
    assert!(!escapes(""));
}

#[test]
fn normalize_joins_components_with_slash() {
    assert_eq!(
        normalize("Sceneryobjects\\Foo/./Bar.sco"),
        "Sceneryobjects/Foo/Bar.sco"
    );
    assert_eq!(normalize("a/b/../c"), "a/c");
    assert_eq!(normalize(""), "");
}

#[test]
fn reject_escape_does_not_panic_without_a_subscriber() {
    reject_escape("../secret.txt", Path::new("/install/root"));
}
