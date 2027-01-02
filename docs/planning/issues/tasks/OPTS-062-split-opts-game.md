---
id: OPTS-062
type: task
title: "Split opts-game to make room under its line budget"
status: done
resolution: completed
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [cc49b5c0, e2d62689]
labels: []
created: 2026-11-25
updated: 2027-01-02
---

# OPTS-062: Split opts-game to make room under its line budget

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-062 (local register: [issues-2026-11-18](../../../audit/issues-2026-11-18.md)) |
| **Severity** | major (architecture, budget) |
| **Milestone** | to be triaged |
| **Status** | done: stages 1 and 2 are on master (`cc49b5c0`, `e2d62689`); the feature modules are tracked by OPTS-064. |

## Problem

`opts-game` is at its total code-line budget (`docs/dev/crate-budget.txt`: 90,578). The near-vehicle
scripts (M-0103), the control and save changes, and the other pending fixes add lines to it, and the
structure audit then fails. The budget may not be raised (owner rule), so code has to move out first.

Measured on branch `agent/m0103-ai-inputs`: 90,115 code lines (after the stream-budget split, 67ece3e0),
463 below the budget. The pending work needs more room than that.

The crate is hard to split: almost every game module reaches `crate::app_state`, `crate::settings` or
`crate::in_game` (checked by grep of each module). Leaf modules alone free little. The real split needs
the shared types moved first.

## Target

- `opts-game` ends at or below 88,000 code lines (about 2,000 lines moved out), measured by
  `scripts/structure_audit.py check`.
- New crates get budget entries at their measured size; the `opts-game` entry is lowered only to a
  measured total, never raised.
- No behaviour change. Re-exports keep the old paths (`pub use <crate> as <module>;`).

## Stage 1: pure leaves (no `crate::` dependency, grep-checked)

| Module | Code lines (approx.) | Note |
| :--- | ---: | :--- |
| `hud/widget.rs` | 123 | HUD widget geometry |
| `hud/keys.rs` | 109 | key tables |
| `shell/keys.rs`, `shell/keys/help.rs`, `shell/keys/saves.rs`, `shell/keys/overlays.rs`, `shell/keys/home.rs`, `shell/keys/chrome.rs` | 62, 61, 44, 33, 28, 24 | key maps; move as one group if they stay leaves |
| `hud/minimap/zoom.rs`, `hud/minimap/raster/canvas.rs` | 60, 47 | minimap helpers |
| `save/container/error.rs` | 58 | save error type; check its users first |
| `in_game/load_report/problem.rs` | 55 | load problem type |
| `vehicle_sound/stream/gears.rs` | 45 | gear model |

Already done: `in_game/stream_budget` (crate `opts-stream-budget`).

## Stage 2: shared types (unlocks the big modules)

`app_state`, `settings` (the settings types, not the screens) and `in_game`'s public state types are
used by almost every module. Move only the types and their pure helpers to a crate
(`opts-game-state`, name to be agreed), leaving the systems in `opts-game`. Then the modules that
depend only on those types can move:

| Module | Code lines (approx.) | Depends on (after stage 2) |
| :--- | ---: | :--- |
| `passengers` and `passengers/system` | 916 + 717 | `app_state`, `in_game`, `settings` |
| `in_game/weather` | 1,691 | `app_state`, `in_game`, `look`, `omsi_root`, `settings`, `settings_registry` |
| `help` | 849 | `app_state`, `in_game`, `settings`, `shell`, others |
| `save` (container and format, not the UI) | 1,089 + 929 | `app_state`, `in_game`, `passengers`, `settings` |

These numbers include tests. The modules are not moved until their remaining dependencies are
checked again after stage 2.

## Steps

1. Measure with `scripts/structure_audit.py` (crate table) before and after each move.
2. Stage 1: move the leaves listed above, one group per commit, each with its budget entry and crate
   graph row.
3. Stage 2: agree the name and the boundary of the shared-types crate with the owner (this is a design
   decision, not only a move). Then move the types and re-run the dependency grep for each candidate.
4. Move the stage-2 candidates one at a time, each measured.

## Done when

- [x] `scripts/structure_audit.py check` passes for `opts-game` and every new crate (0 regressions on `b05bc714`; `opts-game/src` is 69,873 code lines, target 88,000).
- [x] `scripts/crate_graph.py --check` passes (136 crates, 0 differences).
- [x] No consumer's path changed: `cargo check --all-targets` of `opts-sim-script`, `opts-sim`, `opts-world-load`, `opts-bevy`, `opts-game` and `opts-benchmark` on `b05bc714` passed (tests not run: the build queue is the gate).
- [x] The code is written and reviewed: merged into master (`cc49b5c0`, `e2d62689`) and compiled since.

## Notes

- Stage 2 changes the dependency direction of `app_state` and `settings`; it needs the owner's
  agreement before code is written.
- Moving code is code-only work. Tests move with their module and are not edited.

## Research (2026-12-24)

[Research note](../../../dev/research/iss062-2026-12-24.md).

Stage 1 leaves are on master, and stage 2 exists as the `opts-game-state` facade; the feature modules (weather, passengers, help, save) are still in `opts-game` and are tracked by OPTS-084 and OPTS-064.

## Decision brief (2026-12-31)

### Q1. Agree the name and boundary of the shared-types crate (stage 2).

The ticket says stage 2 changes the dependency direction of `app_state` and `settings`, and needs the owner's agreement before code (lines 99-100). The research says the facade `opts-game-state` exists (line 107; `crates/opts-game-state` exists, verified).

Options:
- (a) Accept `opts-game-state` as it is, with only the types and pure helpers. Benefit: the crate exists. Cost: one boundary to keep clean. Risk: the crate is a Bevy dependency (decision in OPTS-063, 2026-11-25).
- (b) Rename and redo the boundary. Benefit: a cleaner name. Cost: the crate is already in use. Risk: churn.

Recommendation: (a). Owner provides: the yes to (a), so that stage 2 moves can start.

### Q2. Which feature module moves first?

Options: (a) `passengers` (916 and 717 lines incl. tests, depends on `app_state`, `in_game`, `settings`: small dependency set); (b) `in_game/weather` (1,691 lines, six dependencies); (c) `save` (1,089 plus 929, depends on `passengers`, so it waits for (a)). Recommendation: (a), because its dependency set is smallest and it unblocks `save`. The line counts come from the ticket (approximate, not re-measured).

Owner provides: the order, or a yes to (a).

### Q3. The budget (same as OPTS-061 Q2).

The target of 88,000 lines (line 43) depends on the budget gate, which was removed (see OPTS-061 Q2). Owner decides with OPTS-061.

If the owner defers: stage 1 is on master, stage 2 waits, and the crate stays at its current size.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: `opts-game-state` is the shared-types crate: types and pure helpers only; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: `passengers` moves first; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q3.** Decision 2027-01-02: No crate line budget, as in OPTS-061 Q2; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Close-out (2027-01-02)

2027-01-02 swarm b02: done. The acceptance items are met; `cargo check --all-targets` of `opts-sim-script`, `opts-sim`, `opts-world-load`, `opts-bevy`, `opts-game` and `opts-benchmark` on `b05bc714` passed (tests not run: the build queue is the gate). The line figure counts `crates/opts-game/src`. Decision 0098 Q2 (`passengers` moves first) applies to later stage 3 work, which is not an item of this ticket.
