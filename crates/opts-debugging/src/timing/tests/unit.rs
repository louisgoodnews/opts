//! Unit tests of `opts-debugging/src/timing.rs`.

use super::*;

#[test]
fn finish_and_drop_emit_named_reports() {
    let report = TimingSpan::start("load_tile").finish();
    assert_eq!(report.name, "load_tile");
    assert!(report
        .format_line()
        .starts_with("timing name=load_tile elapsed_ms="));

    let mut seen = Vec::new();
    let value = timed("step_sim", |r| seen.push(r.name), || 42);
    assert_eq!(value, 42);
    assert_eq!(seen, vec!["step_sim"]);
}
