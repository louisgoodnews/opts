---
id: OPTS-061
type: task
title: "Split opts-bevy to make room under its line budget"
status: dropped
resolution: obsolete
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-065]
commits: [af0f1868]
labels: []
created: 2026-11-25
updated: 2027-01-02
---

# OPTS-061: Split opts-bevy to make room under its line budget

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-061 (local register: [issues-2026-11-18](../../../audit/issues-2026-11-18.md)) |
| **Severity** | major (architecture, budget) |
| **Milestone** | to be triaged |
| **Status** | superseded: by [OPTS-065](../epics/OPTS-065-epic-split-opts-bevy.md) ([decision 0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md), Q1); the moves are on master (`af0f1868`). |

## Problem

`opts-bevy` is at its total code-line budget (`docs/dev/crate-budget.txt`: 45,830). Pending work
(the clamped text textures, the window and lamp fixes, the barrier pivot, the timing logs) would add
about 100 to 150 lines, and the structure audit then fails. The budget may not be raised (owner rule),
so code has to move out of the crate first.

Measured on branch `agent/m0103-ai-inputs` after `87bf161b` (the scene trace and spatial zones are
already split out, 2,272 lines): 43,558 code lines, 2,272 below the budget. That room is not enough for
the pending work plus any growth; the target below keeps room for it.

## Target

- `opts-bevy` ends at or below 43,000 code lines (about 2,000 lines moved out), measured by
  `scripts/structure_audit.py check`.
- Budget entries: the new crates get entries at their measured size; the `opts-bevy` entry is lowered
  to the new total only when that total is measured (never raised).
- No behaviour change. Consumers keep their paths through `pub use <new_crate> as <module>;` in
  `crates/opts-bevy/src/lib.rs`, as already done for `scene_trace` and `spatial_zones`.

## Candidates (no internal `crate::` dependency found, by grep of the module)

| Module (`crates/opts-bevy/src/`) | Code lines (incl. tests) | Depends on | Verdict |
| :--- | ---: | :--- | :--- |
| `light_quality` (`light_quality.rs`, `light_quality/`) | about 1,032 | nothing in the crate | move first: used by bloom, sun_rays, glass, sky_cube, light_cones through `crate::light_quality` |
| `audio` | about 814 | nothing in the crate | move second; `plugin` registers it through `crate::audio` |
| `instancing` (+ `render_stats` depends on it) | to measure | nothing | move with `render_stats` if the pair is at least 200 lines |
| `season`, `texture_sentinel`, `bus_stops`, `ground`, `moon_material` | to measure | nothing (grep) | small; measure, move if clean |

Modules that depend on other modules (`environment`, `weather`, `camera`, `vehicle_*`, `model`,
`control`) are not candidates until their dependencies move.

## Steps

1. Measure every candidate with the audit's own crate table (`scripts/structure_audit.py`), not by
   hand. Record the numbers in this file.
2. Move `light_quality` into `crates/opts-light-quality` (own `Cargo.toml`, workspace member and
   dependency, `pub use opts_light_quality as light_quality;` in `lib.rs`). Fix `pub(crate)` items that
   other modules reach through the old path. Update the crate graph
   (`docs/src/architecture/crate-graph.md`, checked by `scripts/crate_graph.py --check`) and add a
   budget entry at the measured size.
3. Move `audio` the same way.
4. Re-measure, lower the `opts-bevy` budget to the measured total only if the total is at least 2,000
   lines below 45,830 (otherwise keep it as room, as for the scene-trace split), and record the decision.
5. Measure the small candidates and move the clean ones until the target is met.

## Done when

- `scripts/structure_audit.py check` passes for `opts-bevy` and every new crate.
- `scripts/crate_graph.py --check` passes.
- Every moved module's public paths resolve (checked in the test phase: `cargo test -p opts-bevy`
  and the consumers `opts-game` and `opts-benchmark`).
- The code is written and self-reviewed (no build in this phase; expected compile risks are listed in
  the commit body).

## Notes

- Moving code is code-only work. Tests move with their module and are not edited.
- This issue does not change any other crate's budget.

## Research (2026-12-24)

[Research note](../../../dev/research/iss061-2026-12-24.md).

The moves in this issue are already on master and `opts-bevy` is about 40,600 lines, but the budget gate that set the target was removed on 2026-11-27; the issue can likely close as superseded by OPTS-065.

## Decision brief (2026-12-31)

### Q1. Close OPTS-061 as superseded by OPTS-065, or finish its target?

The ticket's target is `opts-bevy` at or below 43,000 code lines, measured against a budget of 45,830 (lines 30, 41). The ticket's own research says the moves are already on master, `opts-bevy` is about 40,600 lines, and the budget gate was removed on 2026-11-27 (line 26 and the research note, `docs/dev/research/iss061-2026-12-24.md`).

Checked here: `scripts/structure_audit.py` contains no budget reference (grep for "budget" gives no match). `docs/dev/crate-budget.txt` does not exist. `scripts/test_structure_audit.py` and several docs still mention the budget file (unverified whether those mentions are stale).

Options:
- (a) Close OPTS-061 as superseded by OPTS-065. Benefit: the ticket matches the code. Cost: none. Risk: if the budget gate comes back, the size target is lost.
- (b) Keep it open and re-measure. Benefit: keeps a size target. Cost: it measures nothing without a gate. Risk: a ticket that cannot close.

Recommendation: (a), unless the owner wants the budget back (Q2).

Owner provides: the choice.

### Q2. Does the line budget come back?

Owner rule: the budget may not be raised (ticket line 32). Options: (a) the budget returns and OPTS-061 and OPTS-062 and OPTS-094 use it; (b) no budget, and the size rules (file and function limits) stay the only size gate (CLAUDE.md §9). Recommendation: (b), since the gate was removed on purpose on 2026-11-27 (ticket line 26). Owner provides: the decision. It also affects OPTS-062 and OPTS-094.

### Q3. Order with OPTS-063.

The remaining splits (light quality, audio, main camera) add Bevy-facing crates. Their Bevy rule was approved in OPTS-063 (owner decision 2026-11-25, option 1). No new question here, but the rule text must be amended first (OPTS-063 Q2).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: OPTS-061 is superseded by OPTS-065. Its status changes in a bookkeeping follow-up, because its acceptance items are not all met; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: No crate line budget. The file and function limits are the only size gate; crate totals are tracking figures; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q3.** Decision 2027-01-02: The Bevy rule text is corrected first; the remaining splits follow it; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Close-out (2027-01-02)

2027-01-02 swarm b02: dropped as superseded by OPTS-065 (decision 0098, OPTS-061 Q1). The remaining split work of `opts-bevy` is tracked there.
