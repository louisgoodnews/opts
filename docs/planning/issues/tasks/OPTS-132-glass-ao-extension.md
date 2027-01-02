---
id: OPTS-132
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
updated: 2027-01-02
---

# OPTS-132: Glass material extension and routing

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-132 (Epic 1 of [M-0175](../../../src/roadmap/phase-12/M-0175.md)) |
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

The extension, its shader and the routing exist, but the routing is in `model/o3d_loading/part_builder/glass_copy.rs`, not `glass/sync.rs`; the normal override, not the occlusion term, is the working fix (OPTS-136).

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Research section (read), Story 1.1 and 1.2 (read). Code pointers checked in this pass: `crates/opts-bevy/src/model/o3d_loading/part_builder/glass_copy.rs` has `glass_copy_of`, which gates on `is_runtime_edited` and the glass surface kind (read, lines around 19-30). The ticket's path `glass/sync.rs:18` was not re-read (unverified).

Open questions: 2.

### Q1. Keep the occlusion-term fix (set `diffuse_occlusion` and `specular_occlusion` to 1), or switch to the normal override that OPTS-136 found to work?

- **(a) Keep the occlusion-term fix as written.** Benefit: matches the ticket. Cost: the ticket's own research says it is not the working fix. Risk: the speckle may persist.
- **(b) Replace the plan with the normal override (OPTS-136), and rewrite Stories 1.1 and 1.2 to match.** Benefit: matches what works; the ticket's text is brought up to date. Cost: a rewrite of the ticket and a new test plan. Risk: low.
- **(c) Drop the extension and keep the current glass copy only.** Benefit: less code. Cost: loses the fix. Risk: the speckle returns on the bus interior.
- **Recommendation: (b).** The research note (ticket line 51) says the normal override is the working fix, and OPTS-135 measured the result. **If deferred:** the ticket keeps a plan that its research calls wrong; the code already in `master` (the extension, the shader) stays.
- **Owner needs to provide:** the choice. No game run is needed to decide; the run is part of OPTS-136/135.

### Q2. Routing location: the ticket says `glass/sync.rs:18`, the research says the routing is in `glass_copy.rs`. Which one is the fix point?

- **(a) Follow the research: fix the routing in `glass_copy.rs`, and correct the ticket's Story 1.2.** Benefit: the ticket points to real code. Cost: one text edit. Risk: none.
- **Recommendation: (a).** **If deferred:** Story 1.2 points to the wrong file; an agent may edit the wrong code.
- **Owner needs to provide:** nothing.

### Also open (not a decision)
Story 1.1 third box (premultiply and alpha test against `glass/look.rs`) is unticked. It needs an agent test, not an owner decision.

### Decision order for this ticket
Q1.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Replace the plan with the normal override of OPTS-136 and rewrite Stories 1.1 and 1.2; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: The fix point is `glass_copy.rs`; correct Story 1.2; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
