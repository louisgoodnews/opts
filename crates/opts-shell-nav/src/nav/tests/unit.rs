//! Unit tests of `opts-shell-nav/src/nav.rs`.

use super::*;

#[test]
fn targets_parse_with_and_without_prefix_and_deep_link() {
    assert_eq!(parse_target("home"), ("home", None));
    assert_eq!(parse_target("screen:settings"), ("settings", None));
    assert_eq!(
        parse_target("screen:settings/graphics"),
        ("settings", Some("graphics"))
    );
    assert_eq!(parse_target("settings/"), ("settings", None));
    assert_eq!(
        parse_target("settings/graphics/filter"),
        ("settings", Some("graphics/filter"))
    );
}
