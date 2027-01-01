//! Unit tests of `opts-cli/src/debug/crashes.rs`.

use super::*;

#[test]
fn a_first_report_name_parses() {
    let r = parse_name("opts-crash-1765000000-4242.txt").unwrap();
    assert_eq!((r.unix_time, r.pid), (1_765_000_000, 4242));
}

#[test]
fn a_collision_number_is_accepted() {
    let r = parse_name("opts-crash-1765000000-4242-3.txt").unwrap();
    assert_eq!((r.unix_time, r.pid), (1_765_000_000, 4242));
}

#[test]
fn other_names_are_not_reports() {
    for name in [
        "notes.txt",
        "opts-crash-x-1.txt",
        "opts-crash-1-2-3-4.txt",
        "opts-crash-1-2.log",
    ] {
        assert!(parse_name(name).is_none(), "{name}");
    }
}
