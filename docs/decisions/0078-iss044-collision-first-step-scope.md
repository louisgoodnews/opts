# 0078: OPTS-044: the collision first step is contact events and the chain test; pedestrians and crash poles are out

- **Status:** accepted
- **Date:** 2026-12-27
- **Decided by:** the decision agent, under the owner's delegation of 2026-12-27
- **Scope:** [OPTS-044](../planning/issues/tasks/OPTS-044-collision-response-beyond-first-version.md); milestone [M-0171](../src/roadmap/phase-18/M-0171.md); the "Not yet" list of [collisions](../src/simulation/collisions.md)

## Context
The first collision version exists. The chain push (`push_part`, `crates/opts-world-load/src/collision/player/chain.rs:12`) and the AI braking for the player's boxes (`crates/opts-traffic/src/obstacles.rs:84`) are already built, so the page's "Not yet" list is stale in part. The research note of 2026-12-23 proposed a scope for each item. The memo of 2026-12-27 recommends option B: contact events and the chain test only.

## Options
- **A.** Every "Not yet" item, including pedestrians. High cost, risk of scope creep.
- **B.** Contact events with `coll_energy`, and a test for the chain push. Low cost. Everything else is out, with a reason.
- **C.** Nothing; only clean up the page. Leaves the chain test and the contact event undone.

## Decision
Option B. The first step of M-0171 is:
1. The contact event `CollisionEvent` and the `coll_energy` value (ticket item 2).
2. A test that the push spreads along a trailer chain and fails when the spread is removed (ticket item 4).

Out of scope, with the reason:
- Sound (item 3): it waits for the audio milestone. The energy event is in M-0171; the sound is not.
- Pedestrians: no person model in the collision path; the milestone covers passengers only.
- `[crashmode_pole]`: no decoded collision shape for it.
- Protected collision meshes (item 5): not in the first version; count them first (see the research note).
- Trees as ghosts (item 6): OMSI has no trunk collision either; trees stay ghosts.
- Per-wheel kerb climbing (item 7): not before a measured need.
- Yaw of the head on a push from a trailer: not in the first version. The push stays a translation of the head, as now. This answers the owner question of the research note; the owner may reopen it.

## Consequences
- The collisions page's "Not yet" list names each item with its decision, so it is a list of decisions and not of omissions.
- The chain test is the next code step (a test, no game change). It is not written in this change; it needs a build and a run.
- Milestone M-0171 scope is unchanged: its item 1 already asks for this marking.
- Reversing one item (for example, sound or yaw) needs a new record.
