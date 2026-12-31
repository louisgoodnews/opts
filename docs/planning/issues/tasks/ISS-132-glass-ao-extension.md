---
id: ISS-132
type: task
title: "Glass material extension and routing"
status: in-progress
resolution: null
priority: low
severity: minor
milestone: M-0175
epic: null
blocked_by: []
relates_to: []
commits: [d6640869]
labels: []
created: 2026-12-24
updated: 2026-12-25
---

# ISS-132: Glass material extension and routing

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-132 (Epic 1 of [M-0175](../../../src/roadmap/phase-12/M-0175.md)) |
| **Severity** | minor (visual; blocks the AO deliverable of M-0122) |
| **Milestone** | [M-0175](../../../src/roadmap/phase-12/M-0175.md) |
| **Status** | in progress: glass copy with its shader exists (`d6640869`); the unticked story boxes below remain |

## Goal

Glass needs an extended material whose fragment shader sets the PBR occlusion terms to 1, and the registered glass must be routed to that handle.

## Story 1.1: the glass material extension

- [x] Add `crates/opts-bevy/src/glass/ext.rs`: a `MaterialExtension` over `StandardMaterial` with the fragment shader hook. Done: the type compiles and three unit tests pass (`glass::ext::tests`); clippy clean on `opts-bevy`.
- [x] Add the wesl fragment file that sets `diffuse_occlusion` and `specular_occlusion` to 1 after `pbr_input_from_standard_material`. Done (`crates/opts-bevy/src/shaders/glass_ao.wesl`): the source test checks the override and its order. Open: the WGSL compile is only checked when the shader loads in a game run.
- [ ] Check the extension keeps the premultiply and alpha behaviour of `glass/look.rs`. Verified by: a unit test comparing the alpha mode before and after.

## Story 1.2: route registered glass to the extended handle

- [ ] Create the extended handle in `glass/sync.rs` (line 18) for every registered glass. Verified by: the registry test stays green.
- [ ] Keep mirrors on their own material. Verified by: a unit test that a mirror handle is unchanged.

## Done when

- All stories above are checked, and the gates pass.

## Research (2026-12-24)

[Research note](../../../dev/research/iss132-2026-12-24.md)

The extension, its shader and the routing exist, but the routing is in `model/o3d_loading/part_builder/glass_copy.rs`, not `glass/sync.rs`; the normal override, not the occlusion term, is the working fix (ISS-136).
