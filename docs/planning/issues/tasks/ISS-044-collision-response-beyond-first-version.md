---
id: ISS-044
type: task
title: "Collision response beyond the first version"
status: in-progress
resolution: null
priority: low
severity: minor
milestone: M-0171
epic: null
blocked_by: []
relates_to: []
commits: [a63a5730, 59dac322]
labels: []
created: 2026-11-22
updated: 2026-12-31
---

# ISS-044: Collision response beyond the first version

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-044. Research item RG-03 in the [feature report](../../../audit/feature-research-omsi-lotus-2026-11-22.md), section 4 |
| **Severity** | minor |
| **Milestone** | [M-0171](../../../src/roadmap/phase-18/M-0171.md) Collision Response: Passengers, Police and Ambulance (proposed 2026-11-22) |
| **Status** | in progress: `a63a5730` (2026-12-29) added `CollisionEvent` + `coll_energy` (`event.rs`) and updated the "Not yet" list in `docs/src/simulation/collisions.md` per decision 0078; the chain-push test `large_trailer_push_clamps_joint_and_spreads_remainder_to_head` exists (`chain.rs:106`). **Open:** Done when point 2, proof that this test fails when the spread is removed (no such run is recorded); the owner's question whether the head yaws from a push on a trailer; whether the collision energy event goes into M-0171 or the audio milestone. |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |

## Problem

OPTS has a first version of collision response, and the collisions page lists what is still open.

- The first version covers static objects, AI vehicles and ground steps ([collisions](../../../src/simulation/collisions.md)).
- The page's own "Not yet" list names pedestrians and `[crashmode_pole]` (line 35).
- Item 4 of the page notes that `player_collisions` pushes the head of a bus or trailer only (line 28). The push is not spread along the chain.
- OMSI 2 lists accident handling as community guidance. LOTUS says its collision physics are not yet implemented. The report uses both as context, not as a spec.

The trailer seam test (ISS-011) is a separate question about the joint. It is not part of this issue.

## Scope limit

Clean-room rule ([ADR-0002](../../../src/adr/0002-clean-room-policy.md)). Any response model must be specified from OPTS's own measurements and public documentation. Do not use OMSI or LOTUS internals, and do not copy their script or accident text.

## Work

1. Decide which of the open items are in scope: contact with people, the push along a trailer chain, and vehicle-to-vehicle contact beyond the first version.
2. For each in-scope item, write the rule in the collisions page before any code. State the input (contact point, mass, joint), the output (the displacement), and what is measured.
3. Give the push along the chain its own test, as the page's item 4 asks, if the chain push is in scope.
4. Record the out-of-scope items in the page so that "Not yet" is a list of decisions, not of omissions.

## Done when

- The collisions page's "Not yet" list has each item marked either in scope with a milestone, or out of scope with a reason.
- If the chain push is in scope, a test shows the push spreads along the chain and fails when the spread is removed.

## Research (2026-12-23)

Research note: [collisions, emergency vehicles and passenger thresholds (ISS-044, ISS-054)](../../../dev/research/iss044-054-collisions-emergency-2026-12-23.md).

- Answered: the chain push is built (`push_part`, `crates/opts-world-load/src/collision/player/chain.rs:12`) and the AI already brakes for the player's boxes as phantom agents (`crates/opts-traffic/src/obstacles.rs:84`); the page's "Not yet" and item 4 are stale (section 4).
- Answered: each "Not yet" entry has a proposed scope. In scope: contact events and `coll_energy` (first step), a test for the chain push, and protected collision meshes (count first). Out of scope: sound, pedestrians, `[crashmode_pole]`, per-wheel blocking, trees as ghosts (section 4).
- Answered: a push on trailer k turns it about its hitch up to its joint limit and passes the rest forward to the head, which is translated only (section 4.8). No test covers it yet.
- Open for the owner: whether the head should yaw from a push on a trailer, and whether the collision energy event goes into M-0171 or the audio milestone.
- Open for a run: the test in section 4.8 has not been written or run (no build here).

## Mutation proof (2026-12-31)

Mutations were applied one at a time in the worktree (not committed) and restored with `git checkout`. Test command: `cargo test -p opts-world-load --lib chain`. Baseline: 4 passed (exit 0).

| Mutation (in `chain.rs`) | Failing test | Assertion text |
| :--- | :--- | :--- |
| (a) remainder not handed to the unit ahead (the `if left.length() > SPREAD_MIN_M { push_part(...); place(...) }` block removed) | `large_trailer_push_clamps_joint_and_spreads_remainder_to_head` | `excess push must spread forward into the head` |
| (a) same mutation | `small_trailer_push_is_mostly_absorbed_by_joint_rotation` | `expected small radial remainder, got 0.0000 m` |
| (b) joint angle not clamped (`.clamp(-max_alpha, max_alpha)` removed) | `large_trailer_push_clamps_joint_and_spreads_remainder_to_head` | `assertion failed: (alpha.abs() - sim.consist[0].max_alpha).abs() < 1e-4` |
| (c) push goes to the head only (early head translation for every part) | `large_trailer_push_clamps_joint_and_spreads_remainder_to_head` | `assertion failed: (alpha.abs() - sim.consist[0].max_alpha).abs() < 1e-4` |
| (c) same mutation | `small_trailer_push_is_mostly_absorbed_by_joint_rotation` | `assertion failed: sim.consist[0].heading.abs() > 0.2` |

Reading: every mutation makes at least one existing test fail, so no new test was needed for this proof. Mutation (c) is caught by the joint assertions, not by the head-distance check: a head-only push also moves the head by more than 0.5 m, so the "spreads" wording of that test is proven only by mutation (a). Not covered: a three-vehicle chain and a push in the reverse direction; the two existing tests use one trailer and a push in +x.
