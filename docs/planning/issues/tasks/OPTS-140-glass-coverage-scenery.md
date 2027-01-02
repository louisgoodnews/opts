---
id: OPTS-140
type: task
title: "Glass copies on scenery and tile vehicle models, and the visual checks"
status: blocked
resolution: null
priority: low
severity: minor
milestone: M-0176
epic: null
blocked_by: []
relates_to: []
commits: [1214b8ff, f1b9a97a, 86701345]
labels: []
created: 2026-12-04
updated: 2027-01-02
---

# OPTS-140: Glass copies on scenery and tile vehicle models, and the visual checks

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-140 (Epic 4 of [M-0176](../../../src/roadmap/phase-12/M-0176.md)) |
| **Severity** | minor (visual; AO on only) |
| **Milestone** | [M-0176](../../../src/roadmap/phase-12/M-0176.md) |
| **Status** | blocked: the four visual checks of Story 4.2 need a game run and the owner's look |

## Goal

Scenery objects (`tile/meshes.rs`) and tile vehicle models (`tile/meshes/vehicle_model.rs`) load with `None`. The stream of tiles already holds the bundle with glass in scope (`tile/streaming.rs`).

## Story 4.1: pass the store to scenery and tile models

- [x] Thread the store from `stream_world_tiles` through `tile/object.rs`, `tile/meshes.rs`, `tile/special.rs`, `tile/attached.rs`, `tile/finish/spawn.rs`, `tile_build.rs` and its steps. Done: scenery objects get the store in `load_sco_meshes`; the tile model and terrain paths take it and do not use it; the loading-screen entry `load_next_tile` builds no glass copies (the game streams through `advance_tile_loading`). Clippy clean; 112 world-load tests pass. Done (2026-12-04): the tile vehicle models (`meshes/vehicle_model.rs`) pass the store to their segment loader.
- [x] Scenery light maps and the copy: light-mapped scenery glass gets the copy, and its light map is driven through that copy ([decision 0072](../../../decisions/0072-iss144-scenery-glass-light-maps.md), option 2, `86701345`; trace in [OPTS-144](OPTS-144-scenery-light-map-glass.md)). Rewritten 2027-01-02 (decision 0099, OPTS-140 Q1): the earlier rule that such parts keep the standard material is not in force.

## Story 4.2: visual checks

- [ ] Cabin pose (bus), AO on and off, compared with the earlier pictures (OPTS-135 method).
- [ ] Traffic bus at 20 to 30 m, AO on and off (OPTS-138).
- [ ] Train window from a platform, AO on and off (OPTS-139).
- [ ] Scenery facade with glass windows at street level, AO on and off.
- [ ] Owner's look at the before and after images before closing M-0176.

## Done when

- All stories above are checked, and the gates pass.

## Research (2026-12-24)

[Research note](../../../dev/research/iss140-2026-12-24.md)

The store is threaded through the scenery and tile-model paths, and the scenery light-map question is answered by OPTS-144 (decision 0072, option 2); the four visual checks and the owner's look remain open.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Story 4.1 and 4.2 and the Research section (read). The stale exclusion wording is confirmed by the OPTS-144 trace (OPTS-144 "Finding": the light-mapped scenery glass part gets a copy at `assemble.rs:121`, read in that ticket; not re-read here, unverified).

Open questions: 2.

### Q1. Story 4.1's last box (scenery light maps and the copy): close it, since decision 0072 has settled it?

The ticket says "scenery parts with light maps keep the standard material". OPTS-144 found this is not true in the code, and the owner chose option 2 (decision 0072, the glass light-map system is in code).

- **(a) Rewrite Story 4.1 to say: light-mapped scenery glass is driven through its copy (decision 0072); tick the box with the OPTS-144 reference.** Benefit: the ticket matches the code. Cost: one text edit. Risk: none.
- **(b) Leave it unticked until the night capture in OPTS-144 is done.** Benefit: strict. Cost: the ticket stays open on a settled decision.
- **Recommendation: (a)**, with the night capture tracked in OPTS-144 only. **If deferred:** the ticket carries a wrong rule; nothing else changes.
- **Owner needs to provide:** nothing.

### Q2. Schedule the four visual checks and the owner's look before M-0176 closes.

The checks are: cabin pose, traffic bus (OPTS-138), train window (OPTS-139 and OPTS-142), scenery facade (OPTS-143). All need a game session. The owner's look is the last box.

- **(a) One game session covers the cabin pose, the facade and the night check; traffic and train follow OPTS-141 and OPTS-142.** Benefit: fewer sessions. Cost: one long session. Risk: low.
- **Recommendation: (a).** **If deferred:** M-0176 cannot close, and the glass work stays at "visual check pending".
- **Owner needs to provide:** the game session time and the final look.

### Decision order for this ticket
Q1 (cheap), then Q2 (scheduling).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Rewrite Story 4.1 to follow decision 0072, and tick it with the OPTS-144 reference; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: One game session covers cabin, facade and night; traffic and trains follow OPTS-141 and OPTS-142. The owner's look stays open; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

2027-01-02 swarm b07: blocked, the four visual checks of Story 4.2 need game runs, and the owner's look is open (decision 0099, OPTS-140 Q2); Story 4.1 is ticked
