//! Unit tests of `opts-debugging/src/crash/recent.rs`.

use super::{RecentLines, RECENT_LINE_CAPACITY};

#[test]
fn recent_lines_keeps_only_the_last_n_lines() {
    let mut lines = RecentLines::new();
    let total = RECENT_LINE_CAPACITY + 50;
    for index in 0..total {
        lines.push(format!("line {index}"));
    }
    let kept = lines.snapshot();
    assert_eq!(kept.len(), RECENT_LINE_CAPACITY);
    assert_eq!(lines.len(), RECENT_LINE_CAPACITY);
    assert_eq!(kept.first().map(String::as_str), Some("line 50"));
    assert_eq!(kept.last().map(String::as_str), Some("line 249"));
}

#[test]
fn a_new_buffer_is_empty() {
    let lines = RecentLines::new();
    assert!(lines.is_empty());
    assert!(lines.snapshot().is_empty());
}
