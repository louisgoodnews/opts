---
id: OPTS-065
type: epic
title: "Epic: split opts-bevy into smaller crates"
status: blocked
resolution: null
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-061]
commits: []
labels: []
created: 2026-11-25
updated: 2027-01-02
---

# OPTS-065: Epic: split opts-bevy into smaller crates

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-065 (local register: [issues-2026-11-18](../../../audit/issues-2026-11-18.md)) |
| **Severity** | major (architecture, budget) |
| **Milestone** | none; epic. Supersedes [OPTS-061](../tasks/OPTS-061-split-opts-bevy.md) |
| **Status** | blocked: `opts-bevy/src` is about 40,900 code lines; stages 3 and 4 (about 5,900 lines to move) need one sub-issue per area. |

## Problem

`opts-bevy` holds about 46,000 code lines and sits at its budget (45,830, `docs/dev/crate-budget.txt`).
Each feature added to it grows it further, and its budget may not be raised (owner rule). It must be
split into smaller crates so that each area can grow in its own crate and the budget check holds.

Measured on branch `agent/m0103-ai-inputs` after the scene-trace and spatial-zones split:
43,558 code lines. Branch `agent/iss-061-split-opts-bevy` has light-quality, audio and the main-camera
marker moved out as well (estimated 41,700). Neither is merged.

## Epic targets

- Each split-out crate has its own budget entry at its measured size.
- `opts-bevy` ends at or below 35,000 code lines, leaving room for the pending feature work. The number
  is re-measured after each stage.
- No behaviour change. Consumers keep their paths through `pub use <crate> as <module>;`.
- Stages are merged one at a time, each checked with `scripts/structure_audit.py check` and
  `scripts/crate_graph.py --check`.

## Stages

1. **Leaves (done on branches, not merged):** scene trace and spatial zones (commit `87bf161b`); light
   quality, audio and the main-camera marker (OPTS-061 branch).
2. **Small leaves to measure and move:** `instancing` with `render_stats` (about 420 lines), `ground`
   (about 200), `season` (about 70), `bus_stops` (about 70), `moon_material` (about 60),
   `texture_sentinel` (about 30). Each is moved only if its `crate::` references are all inside the
   moved set or in a crate already split out.
3. **Shared types (needs the owner's decision):** the types and pure helpers that many modules use
   (the camera and vehicle component types, `ai_variables`, the script variable types). A shared crate
   needs `bevy` as a direct dependency, which ties to [OPTS-063](../tasks/OPTS-063-bevy-dependency-rule.md).
4. **Large areas, one sub-issue each once stage 3 is in:** `control` (about 4,000 lines: the control
   protocol server and its handlers), `capture` (about 2,900), `mirrors` (about 2,800), `scenery_runtime`
   (about 2,300), `texture` (about 2,100), `model` (about 1,700), `terrain` (about 1,400), `weather`
   (about 1,400), `light_cones` (about 1,400), `camera` (about 1,300).

## Decisions needed before stage 3

1. The boundary of the shared-types crate, the same question as for `opts-game` in
   [OPTS-064](OPTS-064-epic-split-opts-game.md).
2. Whether a crate may depend on `bevy` directly ([OPTS-063](../tasks/OPTS-063-bevy-dependency-rule.md)). Stage 3
   cannot start without it.

## Method (for every stage)

1. Measure with the audit's crate table, not by hand.
2. Check the module's `crate::` references by grep; move it only if they are all inside the moved set
   or in a crate already split out.
3. Move the module with its tests (tests are moved, not edited).
4. Add the crate to the workspace, to `crates/opts-bevy/Cargo.toml`, to the budget file at its measured
   size, and to the crate graph (node, edge and row).
5. Lower the `opts-bevy` budget only to a measured total after a stage is merged; never raise it.

## Done when

- `opts-bevy` is at or below 35,000 code lines, measured by the audit.
- Every split-out crate has a budget entry and a crate-graph row.
- No consumer path changed (checked in the test phase).

## Notes

- Stage 3 changes which crate owns the shared component and resource types; it is a design decision
  and no code is written for it before the owner decides.

## Research (2026-12-24)

[Research note](../../../dev/research/iss065-2026-12-24.md).

Stages 1 and 2 are on master and `opts-bevy` is about 40,600 lines; stage 3 (shared component types) is the open decision, and the 35,000 target has no gate.

## Decision brief (2026-12-31)

**Number of open questions: 3.**

### Q1. Boundary of the shared-types crate (stage 3)

Same question as OPTS-064 Q1. The shared crate holds the camera and vehicle component types, `ai_variables` and the script variable types. Option A: types and pure helpers only, systems stay in `opts-bevy` (the rule in OPTS-064). Option B: move the whole component set, with systems (larger, harder to reverse). **Recommendation: A**, the same rule as OPTS-064, so one rule covers both epics.

### Q2. Bevy dependency for the shared crate (OPTS-063)

Answered by the owner's "Bevy routing" decision of 2026-11-26 (recorded in OPTS-084 and OPTS-126): a new crate imports Bevy through `opts-bevy`, with no new exemption. **Recommendation: record this as the answer.** Stage 3 is not blocked by Bevy any more.

### Q3. The 35,000-line target for `opts-bevy`

The ticket says `opts-bevy` is about 40,600 lines after stages 1 and 2 (the research of 2026-12-24), and the target has no gate. The current count is not re-measured here (unverified).

- **A. Keep the 35,000 target and a gate at the measured size.** Benefit: growth is caught. Cost: stage 4 has to be planned to reach it.
- **B. Re-base the target on the measured size after stage 3.** Benefit: realistic. Cost: less pressure.

**Recommendation: A for the gate, B for the target's number**, re-measured after each stage as the ticket says.

**If the owner defers:** stage 3 stays blocked on Q1 only if Q1 is not answered; Q2 is already answered.

**Owner needs:** Q1 (A); Q3 (A or B); the current `opts-bevy` count from the audit.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Types and pure helpers only; systems stay in `opts-bevy`; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: Answered by the Bevy routing decision of 2026-11-26: import through the facade; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q3.** Decision 2027-01-02: 35,000 lines stays the target, re-measured after each stage; it is not a gate; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Close-out (2027-01-02)

2027-01-02 swarm b02: blocked, the 35,000 target needs the large splits of stages 3 and 4, which have no sub-issues and do not fit one change. Measured on `b05bc714` with `scripts/structure_audit.py json`: `crates/opts-bevy/src` has 40,874 code lines. The large modules depend on each other (`capture` on `control`, `control` on `capture`, `mirrors`, `weather` and more), so the shared types come first (decision 0098, Q1). A possible first step is `texture` with `texture_filter`, which has no other `crate::` reference.
