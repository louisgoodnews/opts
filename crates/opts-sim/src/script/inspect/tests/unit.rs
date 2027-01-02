//! `writes` against the full scan it replaced: the table lookup must agree for every name.

use super::*;

/// The former implementation: any `Store` op to the id of `name` in any block.
fn full_scan(e: &ScriptEngine, name: &str) -> bool {
    let Some(id) = e.program.names.vars.get(name) else {
        return false;
    };
    e.program.blocks.iter().any(|b| {
        b.ops
            .iter()
            .any(|op| matches!(op, Op::Store(i) if *i == id))
    })
}

fn sample() -> ScriptEngine {
    let (e, _) = ScriptEngine::from_sources(&[(
        "w.osc",
        "{init}\n1 (S.L.init_only)\n{end}\n\
         {frame}\n(L.L.rd) (L.L.r) 2 + (S.L.wf)\n(S.$.r_text)\n{end}\n\
         {trigger:go}\n(L.S.Timegap) (S.L.WT)\n{end}\n\
         {frame_ai}\n(S.$.ai_text) (L.$.ai_text)\n{end}",
    )]);
    e
}

/// Checks every name the engine knows, plus unknown and differently cased ones, against the scan.
fn assert_all_names_agree(e: &ScriptEngine) {
    let mut names: Vec<String> = e.variables().into_iter().map(|(n, _)| n).collect();
    names.extend(e.string_variables().into_iter().map(|(n, _)| n));
    names.extend(["nope", "", "WF", "Wt"].map(str::to_owned));
    let mut stored = 0;
    for name in &names {
        let want = full_scan(e, name);
        assert_eq!(e.writes(name), want, "writes({name:?})");
        stored += usize::from(want);
    }
    assert!(
        stored > 0 && stored < names.len(),
        "mix of stored and not stored names"
    );
}

#[test]
fn lookup_matches_the_full_scan_for_every_name() {
    let mut e = sample();
    assert_all_names_agree(&e);
    for _ in 0..1_000 {
        e.run_frame(1.0 / 60.0, false);
        e.run_frame(1.0 / 60.0, true);
    }
    assert_all_names_agree(&e);
}

#[test]
fn known_written_read_only_string_and_unknown_names() {
    let e = sample();
    assert!(e.writes("wf"));
    assert!(e.writes("WT"));
    assert!(!e.writes("rd"), "only loaded");
    assert!(e.writes("init_only"), "a store in an init block counts");
    // Float and string names are numbered separately: the string store to `r_text` must not
    // mark the float `r` as written.
    assert!(!e.writes("r"), "string stores do not count as float writes");
    assert!(!e.writes("ai_text"), "a string variable is not a float");
    assert!(!e.writes("nope"));
}

#[test]
fn names_interned_after_the_build_are_not_written() {
    let mut e = sample();
    let late = e.variable_id("late");
    assert!(!e.writes("late"));
    assert_eq!(full_scan(&e, "late"), e.writes("late"));
    e.set_id(late, 3.0);
    assert!(!e.writes("late"));
    assert!(e.fork().writes("wf"));
}
