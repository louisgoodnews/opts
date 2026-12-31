---
id: ISS-140
type: task
title: "Glass copies on scenery and tile vehicle models, and the visual checks"
status: in-progress
resolution: null
priority: low
severity: minor
milestone: M-0176
epic: null
blocked_by: []
relates_to: []
commits: [1214b8ff, f1b9a97a]
labels: []
created: 2026-12-04
updated: 2026-12-25
---

# ISS-140: Glass copies on scenery and tile vehicle models, and the visual checks

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-140 (Epic 4 of [M-0176](../../../src/roadmap/phase-12/M-0176.md)) |
| **Severity** | minor (visual; AO on only) |
| **Milestone** | [M-0176](../../../src/roadmap/phase-12/M-0176.md) |
| **Status** | in progress: store threaded through scenery and tile models (`1214b8ff`, `f1b9a97a`); the visual checks and the owner's look are open |

## Goal

Scenery objects (`tile/meshes.rs`) and tile vehicle models (`tile/meshes/vehicle_model.rs`) load with `None`. The stream of tiles already holds the bundle with glass in scope (`tile/streaming.rs`).

## Story 4.1: pass the store to scenery and tile models

- [x] Thread the store from `stream_world_tiles` through `tile/object.rs`, `tile/meshes.rs`, `tile/special.rs`, `tile/attached.rs`, `tile/finish/spawn.rs`, `tile_build.rs` and its steps. Done: scenery objects get the store in `load_sco_meshes`; the tile model and terrain paths take it and do not use it; the loading-screen entry `load_next_tile` builds no glass copies (the game streams through `advance_tile_loading`). Clippy clean; 112 world-load tests pass. Done (2026-12-04): the tile vehicle models (`meshes/vehicle_model.rs`) pass the store to their segment loader.
- [ ] Check scenery light maps and their systems before enabling the copy on scenery. Verified by: a note in this issue.

## Story 4.2: visual checks

- [ ] Cabin pose (bus), AO on and off, compared with the earlier pictures (ISS-135 method).
- [ ] Traffic bus at 20 to 30 m, AO on and off (ISS-138).
- [ ] Train window from a platform, AO on and off (ISS-139).
- [ ] Scenery facade with glass windows at street level, AO on and off.
- [ ] Owner's look at the before and after images before closing M-0176.

## Done when

- All stories above are checked, and the gates pass.

## Research (2026-12-24)

[Research note](../../../dev/research/iss140-2026-12-24.md)

The store is threaded through the scenery and tile-model paths, and the scenery light-map question is answered by ISS-144 (decision 0072, option 2); the four visual checks and the owner's look remain open.
