---
id: ISS-094
type: task
title: "Move the tests out of src/ into their own tests/ directories"
status: in-progress
resolution: null
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: [ISS-093]
commits: [1dd6a911]
labels: []
created: 2026-11-26
updated: 2026-12-25
---

# ISS-094: Move the tests out of src/ into their own tests/ directories

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-094 (owner decision, 2026-11-26) |
| **Severity** | major (budget accounting; the split counts depend on it) |
| **Milestone** | none; owned by ISS-093 (code audit, restructuring and monitoring) |
| **Status** | in progress: batch B1 landed (`1dd6a911`); the other crates remain. Owner decisions 2026-12-21 and 2026-12-22: move all test modules into tests/ directories, including the 362 sibling tests.rs files (2026-12-22: the issue's count is the target; the planning count of 355 is not used), one crate at a time; where a moved test needs a private item, make it `pub` and hide it from the rustdoc (widening route A, owner decision 2026-12-22), and list every widening in the issue before merging. |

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
- Each crate's budget is at its measured size, and no budget was raised.
- Every moved test still exists, unedited.

**Batch B1 (2026-12-22, `agent/iss094-batch1`):** `opts-wav` moved: `src/tests.rs` to `tests/decode.rs`, six tests pass (`cargo test -p opts-wav`); 0 widenings needed.

**Skipped gate (batch B1, merged 2026-12-22 on the opts-wav result):** the full workspace gate (`cargo test --workspace --all-features --no-fail-fast`) did not complete. Three fresh-environment attempts ran out of disk during the build (about 69 GB needed). The owner approved the merge on the opts-wav result. Run by hand: `cargo test -p opts-wav` passed 6 of 6, exit 0 (2026-12-22). Still to run: the full workspace gate before the next batch merges.

## Research (2026-12-24)

[Research note](../../../dev/research/iss094-2026-12-24.md). Three of the four named crates are already moved; the `opts-traffic` module at `src/agent.rs:242` is still in `src/`. The budget clause cannot be met because the budget file was removed, and the widening decision is still open.
