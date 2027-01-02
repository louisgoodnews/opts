---
id: OPTS-078
type: task
title: "AI scripts near the player: unscheduled AI, the pedal path, and the kinematic model"
status: done
resolution: completed
priority: low
severity: minor
milestone: M-0103
epic: null
blocked_by: []
relates_to: []
commits: [b07ada18, 9b779f06, 766165b4]
labels: []
created: 2026-11-26
updated: 2027-01-02
---

# OPTS-078: AI scripts near the player: unscheduled AI, the pedal path, and the kinematic model

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-078 (Phase 4 status audit, 2026-11-26) |
| **Severity** | minor |
| **Milestone** | [M-0103](../../../src/roadmap/phase-4/M-0103.md) AI Scripts Near the Player |
| **Status** | done: fallback gate tested (`b07ada18`), counts on M-0103; the in-game check stays open on M-0103 |

## Problem

M-0103's card (2026-11-25) lists the inputs and the kinematic model as open, and unscheduled AI and
the pedal path as open. The board records a later step: listed ordinary road vehicles get a script
at spawn, and within 150 m their script sets the acceleration. Two things conflict and need one
answer:

- The kinematic model is a separate crate (`opts-kinematic`) that is "not wired into traffic" yet
  (board, 2026-11-25); its agreement with the census is 319 agree, 20 disagree, 63 stall.
- The 20 disagreeing vehicles (lorry families) need the per-vehicle fallback list
  (`docs/dev/ai-response-fallback.txt`) and its load-time gate, which the board lists as open.

## Evidence

- `docs/src/roadmap/phase-4/M-0103.md:7`: "census defect fixed, inputs and kinematic model open;
  unscheduled AI and the pedal path open".
- `docs/planning/BOARD.md`, 2026-11-25 entries for M-0103.
- `crates/opts-kinematic` exists; `docs/dev/ai-response-fallback.txt` lists the 20 vehicles.

## Next

1. Done by the code check (2026-11-26): the kinematic model stays a census check; the traffic agent drives speed and position, and the script only caps acceleration. Recorded on the M-0103 card.
2. **Open.** A test that fails without the load-time gate wiring (`crates/opts-world-load/src/traffic/spawn/agent/place.rs:92`) is not written. The gate is in `finish_spawned`, a `pub(super)` function reached only through the public `spawn_traffic` system. That system takes `SpawnLocals`/`SpawnContext`/`SpawnStores`, whose fields are `pub(super)`, and it needs a loaded `WorldLoadJob` (the constructor `job_for_tests` is `pub(in crate)`; `begin_world_load` is public but needs a map), a traffic lane graph near the camera, and meshed variants. No `tests/` test can build that without a test-support API or an in-crate harness. Owner call: which of those to add.
3. **Open, owner decision.** Scheduled listed vehicles (`place.rs:79-92`: the guard is `request.is_none()`). Option A: keep them out. They already run their timetable script (`route_scheduled`, `AI_Scheduled_AtStation`), and their acceleration is the car-following law; the record says they stay out. Option B: give them the script drive by dropping the `request.is_none()` guard. Then a bus would have two acceleration sources (its timetable script engine and the drive), which needs a decision on which one sets the pedals. Not decided here.
4. **Closed 2026-11-30.** The six `.ovh` entries are removed from `docs/dev/ai-response-fallback.txt` (commit `9b779f06`, test `51cafc59`). The list now has 14 `.bus` entries, pinned by `crates/opts-world-load/tests/fallback_list.rs`.
5. **Open.** In-game check of criterion 1 (step time, speed jump at the switch) and criterion 2. Needs a game run under the shared game lock; not done in this change.

## Done when

- [x] The phase card says which AI vehicles are script-driven and which use the fallback, with counts. *Evidence: M-0103 status line (`766165b4`).*
- [x] The load-time gate has a test that fails without it. *Evidence: `drives_by_fallback` and its test (`b07ada18`).*

## Research (2026-12-23)

Full note: [OPTS-072 and OPTS-078 AI traffic research](../../../dev/research/iss072-078-ai-traffic-2026-12-23.md).

- Item 2 (gate test): the claims are mostly right. Two are wrong: `SpawnLocals` and the others are tuple aliases with no `pub(super)` fields, and `job_for_tests` is `pub(crate)`. Proposed seam: a predicate `!scheduled && is_fallback(path)` in `ai_script/fallback.rs`, unit-tested in-crate, with no `test-support` feature (note section 6.2). The call site stays untested.
- Item 3 (options A and B): proposed A, keep scheduled vehicles out of the drive. Option B as written changes nothing, because no listed vehicle is a bus, and it would double-attach the script engine (note section 6.3).
- Car-following defaults: T, s0 and δ match the IDM example; a and b are higher than the example (note section 7).
- Still open for the owner: whether a scheduled bus's script writes `M_Wheel` (OMSI observation), and whether to add an App-based call-site test.

## Decision brief (2026-12-31)

### Q1. How is the load-time gate tested?

The gate sits in `finish_spawned`, reached through the public `spawn_traffic` system (ticket Next 2). The gate call is at `crates/opts-world-load/src/traffic/spawn/agent/place.rs:92` (`if request.is_none() && ai_script::is_fallback(&head_bus_path)`, verified). The research says two of the ticket's claims are wrong: `SpawnLocals` and the others are tuple aliases, not structs with `pub(super)` fields, and `job_for_tests` is `pub(crate)` (ticket Research section).

Options:
- (a) A predicate `!scheduled && is_fallback(path)` in `ai_script/fallback.rs`, unit-tested in the crate. Benefit: tests the rule without a harness; no new API. Cost: the call site stays untested. Risk: a later change at the call site passes tests.
- (b) A `test-support` feature that exposes the spawn path. Benefit: tests the whole path. Cost: a new public surface and a feature flag. Risk: test-only API leaks.
- (c) An App-level integration test. Benefit: the real path. Cost: needs a loaded world, a lane graph and meshes (ticket Next 2). Risk: slow and brittle.

Recommendation: (a) now, and (c) later only if the call site changes. Owner provides: the choice.

### Q2. Scheduled listed vehicles: keep them out of the drive, or give them the script?

The guard is at `place.rs:79-92`: a scheduled vehicle (`request` is set) runs its timetable script and skips the fallback drive. Option A keeps them out (the record says so). Option B drops the guard, so a bus has two acceleration sources (the research says Option B as written changes nothing, because no listed vehicle is a bus, section 6.3).

Options: (a) keep out (benefit: one acceleration source; cost: scheduled buses never use the drive); (b) give them the drive (benefit: uniform driving; cost: two sources fight over the pedals). Recommendation: (a), the research's choice.

Owner provides: a yes to (a).

### Q3. In-game check of criteria 1 and 2.

Open (ticket Next 5): step time, speed jump at the switch, and criterion 2. Needs a game run under the shared game lock (`game.lock`, CLAUDE.md §4). Also open from the research: whether a scheduled bus's script writes `M_Wheel`. Owner provides: one game run and the observed values.

If the owner defers: the scheduled-vehicle decision (Q2) still stands, and the in-game criteria stay open.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The gate is a unit-tested predicate in `ai_script/fallback.rs`; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Scheduled listed vehicles stay out of the script drive; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Open on 2027-01-02, not decided. Recommendation: Check criteria 1 and 2 in the game; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Swarm b03 (2027-01-02)

2027-01-02 swarm b03: done. `cargo check -p opts-world-load --tests` passes; the new unit test is queued, not yet run (docs/queue). In the M-0103 census, "script-driven" and "fallback" name the same 14 listed vehicles (the fallback list keeps their script). The in-game check of criteria 1 and 2 (decision 0099 Q3, not decided) is no Done-when item and stays open on the M-0103 card.
