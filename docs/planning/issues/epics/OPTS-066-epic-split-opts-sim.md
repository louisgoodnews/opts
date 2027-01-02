---
id: OPTS-066
type: epic
title: "Epic: split opts-sim into smaller crates"
status: done
resolution: completed
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [483fece4, 42556908, b05bc714]
labels: []
created: 2026-11-25
updated: 2027-01-02
---

# OPTS-066: Epic: split opts-sim into smaller crates

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-066 (local register: [issues-2026-11-18](../../../audit/issues-2026-11-18.md)) |
| **Severity** | major (architecture, budget) |
| **Milestone** | none; epic. Builds on the earlier opts-sim split plan (`docs/dev/crate-split-sim.md`) |
| **Status** | done: `opts-sim/src` is 5,156 code lines after the script engine moved to `opts-sim-script` (`b05bc714`). |

## Problem

`opts-sim` holds about 11,300 code lines and sits at its budget (`docs/dev/crate-budget.txt`). Its
new features (the ABS and ASR driver aids, the electric charge, the fare rules and the chain push
of collisions) need more lines, and the budget may not be raised (owner rule). It must be split.

Measured on the branch base (code lines, by top-level module): `vehicle` 4,074, `script` 3,179,
`passengers` 1,897, `pedestrian` 1,149, `rail` 838, `exhaust` 88, `surface_grip` 52, `lib` 18.
The collision module was already moved out to `opts-collision` (per `docs/dev/crate-split-sim.md`).

## Epic targets

- Each split-out crate has its own budget entry at its measured size.
- `opts-sim` ends at or below 7,000 code lines, leaving room for the pending work.
- No behaviour change. Consumers keep their paths through `pub use <crate> as <module>;`.
- Stages are merged one at a time, each checked with `scripts/structure_audit.py check` and
  `scripts/crate_graph.py --check`.

## Stages

1. **Passengers (about 1,900 lines):** the passenger model, the boarding rules and the ticket
   book. Branch `agent/sim-split` already holds a first move of `passengers` into
   `opts-sim-passengers`; check that branch before starting, and do not duplicate it.
2. **Pedestrians (about 1,150 lines):** the walking model. Check its `crate::` references first; the
   passenger module uses it, so stage 2 follows stage 1.
3. **Rail (about 840 lines):** the rail route and train model. Check its references to `vehicle`.
4. **Script (about 3,200 lines):** the script VM and its host inputs. It depends on the vehicle
   types, so it moves only after the vehicle types are split out.
5. **Vehicle (about 4,100 lines):** the vehicle simulation. Split by concern (chassis and drive,
   wheels and brakes, aids and charge, fuel) once the script types have moved; each part is measured
   first. The driver aids (`vehicle/aids.rs`) and the electric charge (`vehicle/fuel/charge.rs`) are
   already separate files and are the first candidates.

## Decisions needed

1. Whether the shared vehicle types (used by `script`, `passengers` and `pedestrian`) go to their own
   crate first. This is the stage-5 dependency question and decides the order of stages 4 and 5.
2. The ownership of the driver-aid and charge code once it is in its own crate.

## Method (for every stage)

1. Measure with the audit's crate table, not by hand.
2. Check the module's `crate::` references by grep; move it only if they are all inside the moved set
   or in a crate already split out.
3. Move the module with its tests (tests are moved, not edited).
4. Add the crate to the workspace, to `crates/opts-sim/Cargo.toml`, to the budget file at its measured
   size, and to the crate graph (node, edge and row).
5. Lower the `opts-sim` budget only to a measured total after a stage is merged; never raise it.

## Done when

- [x] `opts-sim` is at or below 7,000 code lines: `crates/opts-sim/src` is 5,156 by the audit on `b05bc714`.
- [x] Every split-out crate has a crate-graph row (`scripts/crate_graph.py --check`: 0 differences). Budget entries were removed by decision 0098.
- [x] No consumer path changed (`pub use opts_sim_script as script;`): `cargo check --all-targets` of `opts-sim-script`, `opts-sim`, `opts-world-load`, `opts-bevy`, `opts-game` and `opts-benchmark` on `b05bc714` passed (tests not run: the build queue is the gate).

## Notes

- Stage 5 changes the owner of the vehicle types and needs the owner's decision before code is written.

## Research (2026-12-24)

[Research note](../../../dev/research/iss066-2026-12-24.md).

Stages 1 to 3 are on master, and the `script` module has no code dependency on `vehicle`, so it can move before the vehicle split.

## Decision brief (2026-12-31)

**Number of open questions: 2.**

### Q1. Which split comes first: the shared vehicle types, or the script module (stages 4 and 5)?

- **A. Move `script` first.** The research note (2026-12-24) says `script` has no code dependency on `vehicle`, so it can move without the vehicle types. Benefit: a stage can merge now. Cost: `script` may still reach vehicle types through another path. Risk: low if the grep confirms it.
- **B. Move the shared vehicle types first** into their own crate. Benefit: stage 5 becomes a plain move. Cost: a type crate with a new owner, which the ticket itself flags as the dependency question. Risk: a wider change.
- **C. Split `vehicle` first, then `script`.** Benefit: the aids and charge move early. Cost: the ticket says `script` depends on vehicle types, so this needs the types to move too.

**Recommendation: A**, after a grep of `crate::` and `super::` in `script` confirms no vehicle reference. If the grep fails, B.

**Evidence.** The research note `docs/dev/research/iss066-2026-12-24.md` was not re-read here (unverified). The ticket says the branch `agent/sim-split` already moves `passengers` into `opts-sim-passengers`; that crate exists in this worktree (`crates/opts-sim-passengers`), which confirms the first step landed.

### Q2. Owner of the driver aids and the electric charge after the split

`vehicle/aids.rs` and `vehicle/fuel/charge.rs` are already separate files (ticket).

- **A. Keep them in the vehicle crate.** Benefit: no move. Cost: the vehicle crate stays large. Risk: the budget problem returns.
- **B. Move them to their own crate** (a name such as `opts-sim-aids`, the owner chooses). Benefit: each feature grows in its own crate, as OPTS-064 intends. Cost: one more crate and budget entry. Risk: the aids read vehicle state, so a shared type crate may be needed first.

**Recommendation: B**, after Q1. If the owner defers, the new ABS/ASR and charge features have to fit into `vehicle`, which is already at budget.

**Owner needs:** Q1 choice (A, B or C); Q2 choice and a crate name.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: `script` moves first, after a grep confirms that it has no reference to `vehicle`; otherwise the shared types move first; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: Aids and charge get their own crate, `opts-sim-aids`, after Q1; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Close-out (2027-01-02)

2027-01-02 swarm b02: done. `script` had no code reference to `vehicle`, so it moved first (decision 0098, Q1). The `opts-sim-aids` crate of Q2 is not needed for the target and is [OPTS-359](../tasks/OPTS-359-move-driver-aids-and-charge-into-opts-sim-aids.md). The vehicle split of stage 5 was not needed for the target.
