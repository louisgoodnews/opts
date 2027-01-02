---
id: OPTS-094
type: task
title: "Move the tests out of src/ into their own tests/ directories"
status: done
resolution: completed
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-093]
commits: [1dd6a911, 32f3a4b3, f6a2b9ef]
labels: []
created: 2026-11-26
updated: 2027-01-02
---

# OPTS-094: Move the tests out of src/ into their own tests/ directories

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-094 (owner decision, 2026-11-26) |
| **Severity** | major (budget accounting; the split counts depend on it) |
| **Milestone** | none; owned by OPTS-093 (code audit, restructuring and monitoring) |
| **Status** | done: every test module is in a tests folder (`32f3a4b3`, `f6a2b9ef`) |

## Problem

The crate budgets count every line under `src/`, so the test modules inside `src/` count toward
the limit. In `opts-traffic`, 2,394 of 6,103 counted lines are tests (see the crate-split research,
`docs/dev/research/crate-splits-2026-11-26.md`). The same holds in `opts-light-quality` (485),
`opts-spatial-zones` (455) and `opts-sim-passengers` (778).

## Epic targets

- No `#[cfg(test)]` module with test bodies stays inside `src/` of any crate. Each test moves to a
  `tests/` directory: for a module `a/b.rs`, to `tests/` of its crate, following the crate's
  existing layout (`tests/<module>/...`).
- Tests are moved, not edited. Their assertions and fixtures do not change.
- After each crate's move, its budget is re-measured with `scripts/structure_audit.py` (the json
  mode and the check) and lowered to the measured code total (budgets only shrink).

## Method

1. For each crate, list its `#[cfg(test)]` modules and their line counts (grep).
2. Move each module's tests with `git mv` into the crate's `tests/` (or the module's own test
   directory, when the crate already uses one), with `use` paths rewritten to the crate's public
   paths. Where a test used a private item, the test may need `pub(crate)` access: list each such
   item and stop for a decision rather than widening it silently.
3. Re-measure, and lower the crate's budget to the measured code total.

## Done when

- The structure audit's `code` column no longer includes test code in any crate.
- ~~Each crate's budget is at its measured size, and no budget was raised.~~ Removed 2027-01-02 (decision 0098, OPTS-094 Q2).
- Every moved test still exists, unedited.

**Batch B1 (2026-12-22, `agent/iss094-batch1`):** `opts-wav` moved: `src/tests.rs` to `tests/decode.rs`, six tests pass (`cargo test -p opts-wav`); 0 widenings needed.

**Skipped gate (batch B1, merged 2026-12-22 on the opts-wav result):** the full workspace gate (`cargo test --workspace --all-features --no-fail-fast`) did not complete. Three fresh-environment attempts ran out of disk during the build (about 69 GB needed). The owner approved the merge on the opts-wav result. Run by hand: `cargo test -p opts-wav` passed 6 of 6, exit 0 (2026-12-22). Still to run: the full workspace gate before the next batch merges.

## Research (2026-12-24)

[Research note](../../../dev/research/iss094-2026-12-24.md). Three of the four named crates are already moved; the `opts-traffic` module at `src/agent.rs:242` is still in `src/`. The budget clause cannot be met because the budget file was removed, and the widening decision is still open.

## Decision brief (2026-12-31)

### Q1. Widening private items for moved tests: keep route A, or change the approach?

The owner decided on 2026-12-22 to widen a private item to `pub` and hide it from rustdoc (route A), and to list every widening before merge (ticket line 26). The widening list has to be written in the ticket before each merge (ticket line 50).

Options:
- (a) Keep route A, with a widening list per batch. Benefit: the decided path; tests move unedited. Cost: more `pub` items to hide. Risk: the public surface grows if the hiding is missed.
- (b) Rewrite the tests to use the public API, or keep pure unit tests in `src/`. Benefit: no new `pub`. Cost: tests change, which the epic forbids ("moved, not edited", ticket line 40). Risk: the rule is broken.
- (c) A `test-support` feature. Benefit: one gate for test APIs. Cost: a feature flag per crate. Risk: the same surface growth, behind a flag.

Recommendation: (a) as decided, with the rustdoc hiding checked per batch. The check that items are hidden from rustdoc was not run here (unverified).

Owner provides: a yes to (a), or a change of the decision.

### Q2. The budget clause cannot be met.

The epic says each crate's budget is lowered to the measured total (ticket line 51-55). The budget file is gone (`docs/dev/crate-budget.txt` does not exist, verified). This is the same question as OPTS-061 Q2.

Owner provides: whether the budget file returns. If not, the budget clause is removed from the epic text.

### Q3. Full workspace gate for the next batch.

Batch B1 merged on the `opts-wav` test result only. The full gate did not complete because the build ran out of disk (about 69 GB needed; ticket line 61). Options: (a) run the per-crate test for each batch, and the full gate on a machine with enough disk; (b) accept per-crate results as the gate for this ticket. Recommendation: (a). Owner provides: disk space on a machine, or a decision for (b).

If the owner defers: batches continue on per-crate results, and the full gate stays skipped (the ticket says so).

## Verification note (2027-01-02, branch `agent/verify-wave6`, origin/master `7865a60a`)

Still in-progress. Open:
- Placement: decision [0094](../../../decisions/0094-unit-tests-in-module-tests-folder.md) (`32f3a4b3`, OPTS-337) supersedes the `tests/` wording in part: unit tests sit in `<module>/tests/unit.rs`, which is a tests folder inside `src/`. The migration check (`scripts/migration/move_inline_tests.py --check`) exits 0, but it only moves modules named `tests`. Six inline test bodies remain in `src/`, which the epic target forbids: `crates/opts-bevy/src/reporting/format.rs:101` (`hardware_tests`), `crates/opts-debugging/src/invariant.rs:119` and `:162` (`active_tests`, `inactive_tests`), `crates/opts-game/src/hud/update/fuel.rs:74` (`bar_tests`), `crates/opts-world-load/src/traffic.rs:149` (`honk_tests`), `crates/opts-world-load/src/job/parked.rs:79` (`parked_tests`).
- Budget clause: `docs/dev/crate-budget.txt` does not exist, so no budget can be lowered (done-when item 2). Owner decision open (decision brief Q2).
- Full workspace gate after batch B1 not run (disk); per-crate results only.
- Not verified here: the list of widenings per batch (route A) and whether moved tests are unedited beyond batch B1.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: No private item is widened; the tests become child modules by decision 0094; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: Remove the budget clause from the epic; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q3.** Decision 2027-01-02: Per-crate tests in each batch; the batch run of the build queue is the gate; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Completion (2027-01-02)

2027-01-02 swarm b04: done.

- [x] The audit's code column holds no test code: `python3 scripts/migration/move_inline_tests.py --check` exits 0, no inline test body is left under `crates/*/src`, and no `tests.rs` file is left outside a `tests/` folder (`f6a2b9ef`). `python3 scripts/structure_audit.py check`: 0 regressions.
- [x] Budget clause: removed by decision [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md) (OPTS-094 Q2).
- [x] Every moved test still exists, unedited: 357 files renamed with `git mv` to `<dir>/tests/unit.rs`, six inline modules to `<module>/tests/<name>.rs`. Only relative `include_str!` and `#[path]` lines changed (one directory deeper). `cargo check --tests --all-features` of the touched crates exits 0.

No private item was widened (decision 0098, Q1).
