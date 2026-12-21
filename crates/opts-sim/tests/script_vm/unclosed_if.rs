//! ISS-014: a battery toggle whose `{if}` has no `{endif}` (four HH109 vehicles, which the bus
//! developer's file verification keeps). OPTS assumes the `{endif}` at the end of the block, so
//! the `{else}` is the off branch. These tests pin that on a fixture of the same shape; no game
//! script is copied.

use super::*;

/// The toggle's body in the shape of the HH109 trigger: the key picks the busbar state with an
/// `{if}` that has an `{else}` and no `{endif}`.
const TOGGLE: &str = "(S.L.key) {if}\n1 (S.L.busbar)\n{else}\n0 (S.L.busbar)\n{end}";

#[test]
fn the_else_branch_runs_as_the_off_branch_when_the_key_is_off() {
    let (mut e, _) = ScriptEngine::from_sources(&[(
        "t.osc",
        &format!("{{init}}\n1 (S.L.busbar)\n0 (S.L.key)\n{TOGGLE}"),
    )]);
    e.run_init();
    assert_eq!(e.get("busbar"), 0.0, "the off press zeroes the busbar");
}

#[test]
fn the_if_branch_runs_when_the_key_is_on() {
    let (mut e, _) = ScriptEngine::from_sources(&[(
        "t.osc",
        &format!("{{init}}\n0 (S.L.busbar)\n1 (S.L.key)\n{TOGGLE}"),
    )]);
    e.run_init();
    assert_eq!(e.get("busbar"), 1.0);
}

#[test]
fn the_missing_endif_is_reported_as_a_warning_not_an_error() {
    let (_, diags) = ScriptEngine::from_sources(&[(
        "t.osc",
        &format!("{{init}}\n{TOGGLE}"),
    )]);
    assert!(diags
        .iter()
        .any(|d| d.severity == Severity::Warning && d.message.contains("without {endif}")));
    assert!(diags.iter().all(|d| d.severity != Severity::Error));
}
