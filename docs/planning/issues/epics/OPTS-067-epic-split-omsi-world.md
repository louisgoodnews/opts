---
id: OPTS-067
type: epic
title: "Epic: split opts-game's omsi_world into smaller crates"
status: done
resolution: completed
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-064]
commits: [6c141435, 9acd320c]
labels: []
created: 2026-11-25
updated: 2027-01-02
---

# OPTS-067: Epic: split opts-game's omsi_world into smaller crates

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-067 (local register: [issues-2026-11-18](../../../audit/issues-2026-11-18.md)) |
| **Severity** | major (architecture, budget) |
| **Milestone** | none; epic under [OPTS-064](OPTS-064-epic-split-opts-game.md) |
| **Status** | done: `omsi_world` in `opts-game` is 936 code lines (`6c141435`, `9acd320c`); `opts-world-load` has its own epic, OPTS-357. |

## Problem

`crates/opts-game/src/in_game/omsi_world` is about 20,000 code lines (about 22 % of `opts-game`) and
279 files. It is the largest single area of `opts-game`, and almost every game feature (traffic,
passengers, weather, the vehicle loader, tiles) reaches into it. Stage 2 of OPTS-064 cannot free the
feature modules that depend on it, so it has to be split first.

## Targets

- Each sub-area that becomes a crate has a budget entry at its measured size.
- The `omsi_world` code left in `opts-game` is at most 6,000 code lines.
- No behaviour change; re-exports keep the paths.
- One merge at a time, each checked with `scripts/structure_audit.py check` and `scripts/crate_graph.py --check`.

## Dependencies

- Needs the shared state crate `opts-game-state` (OPTS-064 stage 2) for `WorldLoadJob`-independent types
  (`AppState`, the settings types, the in-game component types). Start only after that branch is
  merged, except for the leaves below.

## Stages

1. **Leaves now (no dependency on the state crate):** the sub-areas of `omsi_world` whose `crate::`
   references are all inside themselves or in crates already split out. Measure each sub-directory
   first (`rail`, `pedestrians`, `tile`, `traffic`, `vehicle`, `vehicle_text`, `load_job`, and the
   smaller ones) with the audit's crate table and by grep.
2. **Traffic (about 3,000 lines, `traffic/`):** move the pure traffic-spawn and motion logic that does
   not touch Bevy systems; the systems stay. Depends on `opts-traffic` and the vehicle-traits crate
   already split out.
3. **Vehicle loading (`vehicle/`, `vehicle_text.rs`):** move the model-independent parts (segments,
   overrides, text and script-texture bindings) once their Bevy types are in the shared crate.
4. **Tiles and loading (`tile/`, `load_job.rs`):** the `WorldLoadJob` system parameter stays in
   `opts-game` (it reads the whole game); split the tile build steps into a crate if they do not.

## Decisions

- Whether `WorldLoadJob` (a system parameter over the whole loader) is split, or stays and the
  dependent code moves around it. Recommended: it stays in `opts-game`, and the code it feeds moves
  out behind a trait. Owner to confirm before stage 4.

## Method

1. Measure with the audit's crate table, not by hand.
2. Check `crate::` references by grep; move a sub-area only when they are all inside it or in a crate
   already split out.
3. Move with its tests (tests are moved, not edited).
4. Add the crate to the workspace, to `crates/opts-game/Cargo.toml`, to the budget file at its measured
   size, and to the crate graph (node, edge and row).
5. Lower the `opts-game` budget only to a measured total after a stage is merged; never raise it.

## Done when

- [x] The `omsi_world` code left in `opts-game` is at most 6,000 code lines: 936 by the audit on `b05bc714`.
- [x] Every split-out crate has a crate-graph row (`scripts/crate_graph.py --check`: 0 differences). Budget entries were removed by decision 0098.
- [x] No consumer path changed: `cargo check --all-targets` of `opts-sim-script`, `opts-sim`, `opts-world-load`, `opts-bevy`, `opts-game` and `opts-benchmark` on `b05bc714` passed (tests not run: the build queue is the gate).

## Research (2026-12-24)

[Research note](../../../dev/research/iss067-2026-12-24.md).

The `omsi_world` code left in `opts-game` is 936 lines; the 20,000 lines moved to `opts-world-load`, so the epic needs retargeting to that crate.

## Decision brief (2026-12-31)

**Number of open questions: 2.**

### Q1. Does `WorldLoadJob` stay in `opts-game`, or move?

The ticket's own recommendation: it stays in `opts-game` (it reads the whole game), and the code it feeds moves out behind a trait.

- **A. Accept the recommendation.** Benefit: no cycle; the job stays where the whole game is visible. Cost: a trait boundary to design. Risk: the trait grows into a second copy of the job.
- **B. Move `WorldLoadJob` into `opts-world-load`.** Benefit: one loader crate. Cost: `opts-world-load` then needs the whole-game state, which is the dependency the ticket wants to avoid. Risk: a cycle.
- **C. Keep the job and move nothing more from `omsi_world`.** Benefit: no design. Cost: the traffic, vehicle and tile stages do not happen.

**Recommendation: A.**

### Q2. The epic's target is already met in its own terms; retarget or close?

The ticket's research note (2026-12-24) says the `omsi_world` code left in `opts-game` is 936 lines, against a target of 6,000, and that about 20,000 lines moved to `opts-world-load`. So the epic must be retargeted to `opts-world-load`, or closed and replaced by a new epic.

- **A. Retarget the epic to `opts-world-load`** with new stages. Benefit: the remaining work stays tracked. Cost: a rewrite of the stages.
- **B. Close this epic as met, and open a new epic for `opts-world-load`.** Benefit: clean records. Cost: a new ticket.

**Recommendation: B.** The measured numbers show this epic's goal is reached.

**If the owner defers:** the epic stays `in-progress` with a target that is already met.

**Owner needs:** Q1 (A); Q2 (A or B).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: `WorldLoadJob` stays in `opts-game`; the code it feeds moves out behind a trait; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: The target counts as met; `opts-world-load` gets its own epic. Closing waits for the other acceptance items; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
  Follow-up: a new ticket is needed.

## Close-out (2027-01-02)

2027-01-02 swarm b02: done. The target counts as met and `opts-world-load` gets its own epic (decision 0098, Q2): [OPTS-357](OPTS-357-epic-split-opts-world-load.md).
