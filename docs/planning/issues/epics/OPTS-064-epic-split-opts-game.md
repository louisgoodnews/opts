---
id: OPTS-064
type: epic
title: "Epic: split opts-game into smaller crates"
status: done
resolution: completed
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-062]
commits: [cc49b5c0, e2d62689, 9acd320c]
labels: []
created: 2026-11-25
updated: 2027-01-02
---

# OPTS-064: Epic: split opts-game into smaller crates

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-064 (local register: [issues-2026-11-18](../../../audit/issues-2026-11-18.md)) |
| **Severity** | major (architecture, budget) |
| **Milestone** | none; epic. Supersedes the open stages of [OPTS-062](../tasks/OPTS-062-split-opts-game.md) |
| **Status** | done: `opts-game/src` is 69,873 code lines, below the 80,000 tracking figure (`9acd320c`). |

## Problem

`opts-game` holds about 90,000 code lines, almost all of them at or over its budget (90,578). Every
new game feature adds to it, and its budget may not be raised (owner rule). It must be split into
smaller crates, so that each feature can grow in its own crate and the budget check holds.

Measured: 89,576 code lines after OPTS-062 stage 1 (branch `agent/iss-062-split-opts-game`, not yet
merged), before the pending feature branches (OPTS-042 to OPTS-054), which add several hundred lines.

## Epic targets

- Every crate that comes out of `opts-game` has its own budget entry at its measured size.
- `opts-game` ends at or below 80,000 code lines (about 10,000 lines out), leaving room for the
  feature branches. The number is a target to be re-measured after each stage.
- No behaviour change. Re-exports keep the old paths (`pub use <crate> as <module>;`).
- Each stage is merged on its own, in order, and checked with `scripts/structure_audit.py check` and
  `scripts/crate_graph.py --check` before the next one starts.

## Stages

1. **Leaves (done on branch, not merged):** seven small groups moved out (OPTS-062 stage 1).
2. **Shared types (needs the owner's decision):** `app_state`, `settings` (the types and their pure
   helpers), and the public state types of `in_game`. Proposed crate name `opts-game-state`. Without
   this stage, the modules below cannot move, because nearly all of them reach these modules.
3. **Feature modules that depend only on stage 2 (in order of size):**
   `in_game/weather` (about 1,700 lines), `save` container and format (about 2,000 lines, UI stays),
   `passengers` and `passengers/system` (about 1,600 lines), `help` (about 850 lines).
4. **Remaining large modules, each measured first:** `in_game/vehicle_menu` (about 3,400), `hud/minimap`
   and `hud/fullmap` (about 3,000), `new_game_screen` (about 2,300), `settings_registry` (about 3,000),
   `in_game/formation_menu` (about 1,400). Each is a separate sub-issue when its turn comes.

## Decisions needed before stage 2

1. The name and the boundary of the shared-types crate (`opts-game-state` proposed). The rule: the
   crate holds types and pure helpers only; systems, UI and Bevy plugins stay in `opts-game`.
2. Whether the crate may depend on `bevy` (see [OPTS-063](../tasks/OPTS-063-bevy-dependency-rule.md), which is
   still open on the rule). Stage 2 needs the answer, since the state types derive Bevy traits.

## Method (for every stage)

1. Measure the candidate with the audit's crate table, not by hand.
2. Check its `crate::` dependencies by grep; move only if all of them are inside the moved set or in
   a crate already split out.
3. Move the module with its tests (tests are moved, not edited).
4. Add the new crate to the workspace, to `crates/opts-game/Cargo.toml`, to the budget file (at its
   measured size) and to the crate graph (node, edge and row).
5. Lower the `opts-game` budget only to a measured total, after the stage is merged; never raise it.

## Done when

- [x] `opts-game` is at or below 80,000 code lines: `crates/opts-game/src` is 69,873 by the audit on `b05bc714` (integration tests in `crates/opts-game/tests` not counted).
- [x] Every split-out crate has a crate-graph row (`scripts/crate_graph.py --check`: 0 differences). Budget entries were removed by decision 0098.
- [x] No consumer path changed: `cargo check --all-targets` of `opts-sim-script`, `opts-sim`, `opts-world-load`, `opts-bevy`, `opts-game` and `opts-benchmark` on `b05bc714` passed (tests not run: the build queue is the gate).

## Notes

- Stage 2 changes the dependency direction of the settings and state types. It is a design decision;
  no code is written for it before the owner decides.
- The epic supersedes the open stages of OPTS-062; that issue stays as the record of stage 1.

## Research (2026-12-24)

[Research note](../../../dev/research/iss064-2026-12-24.md).

Stages 1 and 2 are done (stage 2 as a facade under OPTS-084) and the stage 3 modules are still in `opts-game`; the 80,000 target looks met on grep counts, but its gate was removed.

## Decision brief (2026-12-31)

**Number of open questions: 3.** Two of the three were already answered by owner decisions recorded in OPTS-084; the brief says so.

### Q1. Name and boundary of the shared-types crate (stage 2)

- **A. Treat the landed split as stage 2.** OPTS-084 already created `opts-game-state` and its sub-crates (`opts-in-game-types`, `opts-rail-state`, `opts-game-settings`, `opts-session-vehicles`, `opts-ground-height`). Benefit: no new crate, the decision is recorded as answered. Cost: the budget may need re-measuring. Risk: stage 3 modules may still reach into the wrong crate.
- **B. Create one more shared crate** with the name `opts-game-state` proposed here. Benefit: matches the original plan. Cost: a second crate doing what the first did. Risk: duplication.
- **C. Keep the question open.** Benefit: none. Cost: stage 3 stays blocked.

**Evidence.** `Cargo.toml:252` declares `opts-game-state`. The OPTS-084 research (2026-12-24) says the planned split landed in eight commits on 2026-11-26. The research note for this epic (`docs/dev/research/iss064-2026-12-24.md`) was not re-read here (unverified).

**Recommendation: A.** The boundary rule in the ticket (types and pure helpers only, no systems) is already how OPTS-084 was cut.

### Q2. May the shared crate depend on Bevy? (the OPTS-063 rule)

- **A. Yes, through the `opts-bevy` facade only.** This is what the owner decided for OPTS-084 on 2026-11-26 ("Bevy routing") and for OPTS-126 (facade rule, binding). Benefit: one rule for every crate. Cost: none new. Risk: none new.
- **B. Yes, direct `bevy` dependency.** Cost: adds to the rule-4 list, which the owner has said must not grow (OPTS-127 decision 1).

**Recommendation: A.** The answer is already in force; the ticket should cite it instead of asking again.

### Q3. The 80,000-line target: keep a gate or close it as met?

The ticket's research note says the target "looks met on grep counts, but its gate was removed". The budget file was not found in this worktree, so the measured total is unverified.

- **A. Close as met, with the measured number.** Benefit: clean. Cost: no gate against growth. Risk: growth again.
- **B. Restore a gate at the measured size** (never raised, as the owner's rule says). Benefit: growth is caught. Cost: a budget entry to maintain.

**Recommendation: B**, at the measured size.

**If the owner defers:** stage 3 feature modules stay in `opts-game`, and the epic stays `in-progress`.

**Owner needs:** confirm Q1 (A) and Q2 (A) in writing; the current `opts-game` code-line count from the audit (`scripts/structure_audit.py json`); a yes/no on B.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The landed split (`opts-game-state` and its sub-crates) is stage 2; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: Yes, only through the Bevy facade; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q3.** Decision 2027-01-02: The 80,000-line target is a tracking figure; no gate is restored; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Close-out (2027-01-02)

2027-01-02 swarm b02: done. All three "Done when" items are met; there is no line budget any more (decision 0098), so the budget-entry half of item 2 does not apply. Stages 3 and 4 (weather, `save`, `passengers`, `help` and the large modules) were means to reach the target and are not done; `passengers` would move first (decision 0098, OPTS-062 Q2).
