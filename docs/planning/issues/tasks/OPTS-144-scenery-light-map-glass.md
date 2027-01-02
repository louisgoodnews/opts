---
id: OPTS-144
type: task
title: "Scenery light maps on glass parts: check the exclusion"
status: blocked
resolution: null
priority: low
severity: null
milestone: M-0176
epic: null
blocked_by: []
relates_to: []
commits: [86701345]
labels: []
created: 2026-12-05
updated: 2027-01-02
---

# OPTS-144: Scenery light maps on glass parts: check the exclusion

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | [M-0176](../../../src/roadmap/phase-12/M-0176.md) |
| **Status** | blocked: the night capture of a station pane needs a game run, then the owner's look |

## Problem

Scenery parts with light maps (`light_variable`) keep the standard material (OPTS-140 exclusion). The scenery light-map systems were not traced, so it is not known whether a glass copy could ever miss a light-map change.

## Story 4.1: trace the scenery light-map systems

- [x] Find the systems that edit scenery light maps and their material queries. Verified by: the list below. Done 2026-12-20.
- [x] Decide whether the exclusion stays. Verified by: `docs/decisions/0072-iss144-scenery-glass-light-maps.md`. Done 2026-12-20: option 2, the owner's choice; scenery glass with a light map is driven through its copy (`scenery_runtime/effects/glass_light.rs`, four unit tests).

### Trace (2026-12-20, code on master `deb4c66f`)

- Light variable set: `model/o3d_loading/part_builder/texture_and_material/lighting.rs:6-50` (`[matl_lightmap]` variable, or the night variable).
- Scenery writer: `scenery_runtime/effects/apply.rs:50-66` drives every entity in `rt.light_maps`; the entities come from `scenery_runtime/spawn/meshes.rs:96-103`, which inserts `SceneryLightMap` on parts with a `light_variable`.
- Scenery query: `scenery_runtime/effects.rs:153-161` matches `MeshMaterial3d<StandardMaterial>` only.
- Vehicles and their glass: `vehicle_lights/light_map.rs:60` (`glass_light_map_system`) drives `MeshMaterial3d<GlassMaterial>` (OPTS-142).
- Copy rule: `model/o3d_loading/part_builder/glass_copy.rs:19-30` excludes alpha, free-texture and rendered-text parts (`is_runtime_edited`); it does not exclude light-mapped parts.
- Copy call: `model/o3d_loading/part_builder/assemble.rs:121` and `glass_copy.rs:10`, for every glass part.
- Binding: `model.rs:119-122` binds `glass_ext` in place of the standard material.
- Hierarchy choice: `opts-world-load/src/scenery_objects/finish.rs:26` sends light-mapped scenery objects to the runtime hierarchy only; it does not stop the copy.

### Finding

The exclusion in OPTS-140 ("scenery parts with light maps keep the standard material") is not in the code. A light-mapped scenery glass part gets a `GlassMaterial` copy at `assemble.rs:121` and is bound to it at `model.rs:119`. The scenery light-map query (`effects.rs:153`) only matches `StandardMaterial`, so it does not drive that part. Result, expected from the code and not yet seen in a game run: the light map on a scenery glass pane does not change with its variable (night lighting of station glass, for example) when AO is on. With AO off the copy is not used for the scenery query, so the change is visible only where the copy is bound.

Options for the owner (the decision goes to `docs/decisions/`):
1. Keep the exclusion as OPTS-140 states: scenery parts with `light_variable` skip `glass_copy_of`. Needs a scenery-only flag, because vehicles keep light-mapped copies (OPTS-142).
2. Extend the scenery light-map system to `GlassMaterial` (a glass twin of `SceneryLightMap`), as `glass_light_map_system` does for vehicles.

The code is unchanged in this branch; the finding is recorded only.

## Done when

- All stories above are checked, the owner has looked, and the gates pass.

## Research (2026-12-24)

Desk note: [../research/iss144-2026-12-24.md](../../../dev/research/iss144-2026-12-24.md). Decision 0072 (option 2) is in the code; the note lists what remains (a night capture, and OPTS-140's stale wording).

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Trace and Finding sections (read). Decision 0072 exists (`docs/decisions/0072-iss144-scenery-glass-light-maps.md`, checked by path in this pass). The query line `scenery_runtime/effects.rs` excludes glass parts with `Without<MeshMaterial3d<GlassMaterial>>` (read in this pass, the code has that filter).

Open questions: 2.

### Q1. Night capture: which scenery glass part, and who checks it?

The decision (option 2) is in the code; what remains is a night capture and the owner's look. The ticket asks for a capture showing that the light map on a station pane changes with its variable.

- **(a) Agent captures at night on one station pane with AO on and off; records numbers; owner looks.** Benefit: the claim is measured. Cost: one game session. Risk: low.
- **(b) Owner checks only, without numbers.** Benefit: fast. Cost: no recorded evidence.
- **Recommendation: (a).** **If deferred:** the change stays unverified at night; the code is in.
- **Owner needs to provide:** a night game session and the look.

### Q2. Correct OPTS-140's stale wording (its "exclusion" statement).

- **Recommendation:** edit OPTS-140's Story 4.1 (decided under Q1 in OPTS-140). **If deferred:** the two tickets disagree.
- **Owner needs to provide:** nothing.

### Decision order for this ticket
Q1.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: An agent captures one station pane at night with AO on and off and records the numbers. The owner's look stays open; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Correct the wording in OPTS-140 (its Q1); see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

2027-01-02 swarm b07: blocked, the night capture of one station pane with AO on and off needs a game run, and the owner's look is open (decision 0099, OPTS-144 Q1)
