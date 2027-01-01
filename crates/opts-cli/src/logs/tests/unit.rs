//! Unit tests of `opts-cli/src/logs.rs`.

use super::*;

#[test]
fn the_last_lines_keep_their_order() {
    assert_eq!(last_lines("a\nb\nc\nd", 2), vec!["c", "d"]);
}

#[test]
fn asking_for_more_lines_than_there_are_returns_all() {
    assert_eq!(last_lines("a\nb", 10), vec!["a", "b"]);
}

#[test]
fn a_missing_file_is_a_failure() {
    let rest = vec!["tail".to_string(), "/no/such/opts.log".to_string()];
    assert_eq!(run(OutputMode::Human, &rest), exit::FAILURE);
}

#[test]
fn a_bad_count_is_a_usage_error() {
    let rest = vec!["tail".to_string(), "x.log".to_string(), "many".to_string()];
    assert_eq!(run(OutputMode::Human, &rest), exit::USAGE);
}

#[test]
fn an_unknown_log_command_is_a_usage_error() {
    let rest = vec!["level".to_string()];
    assert_eq!(run(OutputMode::Human, &rest), exit::USAGE);
}
