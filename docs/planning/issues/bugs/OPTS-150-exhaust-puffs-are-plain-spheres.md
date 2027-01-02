---
id: OPTS-150
type: bug
title: "Exhaust puffs are plain grey spheres, not smoke"
status: blocked
resolution: null
priority: low
severity: null
milestone: M-0117
epic: null
blocked_by: []
relates_to: []
commits: [dbd36807]
labels: []
created: 2026-12-08
updated: 2027-01-02
---

# OPTS-150: Exhaust puffs are plain grey spheres, not smoke

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | [M-0117](../../../src/roadmap/phase-11/M-0117.md) |
| **Status** | blocked: the example capture, the frame time at the cap and the owner sign-off need a game run. |

## Problem

The exhaust puffs of a bus at idle look like small, low-resolution spheres in a brown-grey tone, not like exhaust smoke. The effect was added under M-0117 (the outlet and the puff rate); the look of the puffs is not yet done.

Observed 2026-12-08 on the MAN SD200 in the cockpit and external views.

## Where the code is

- `crates/opts-exhaust/src/emit.rs:103-110`: `puff_assets` builds each puff from `Sphere::new(0.5)` and a flat `StandardMaterial` with base colour (0.82, 0.82, 0.8) at alpha 0.45, with no texture.
- `crates/opts-exhaust/src/emit.rs:31-80`: the emitter, the rate and the cap; the rate and the cap are not the cause of the look.
- `crates/opts-exhaust/src/lib.rs:1-6`: the module overview.

## Story 5.1: a smoke look

- [ ] Choose a smoke look: a soft textured billboard with a per-puff alpha curve, or a mesh with noise. Verified by: a decision in `docs/decisions/` and an example capture.
  - Proposed 2026-12-10, owner decision open: [decision 0064](../../../decisions/0064-iss150-exhaust-smoke-look.md).
- [ ] Keep the cost bounded: the cap and the nearest-N choice stay. Verified by: the frame time at the current cap.

## Done when

- The puffs read as exhaust at idle and at speed in the cockpit and external views, the frame time stays within the target, and the owner has looked, and the gates pass.

## Research (2026-12-24)

Desk note: [../research/iss150-2026-12-24.md](../../../dev/research/iss150-2026-12-24.md). Decision 0064 (option A) is accepted but not built. The note lists the code at emit.rs and the open frame-time and capture steps.

## Decision brief (2026-12-31)

Decision 0064 (option A) is accepted (2026-12-21). What stays open is the list of seven points in `docs/decisions/0064-iss150-exhaust-smoke-look.md` ("What the owner must decide").

### Q1. Which look target: realistic or stylised?

- **Options**
  - A. Realistic: grey-white, soft, slow expansion. Benefit: matches the reported expectation. Cost: subtler puffs, harder to see in captures. Risk: the owner still calls it "balls".
  - B. Stylised: clearly readable puffs at a distance. Benefit: reads as exhaust from far. Cost: less realistic. Risk: low.
- **Recommendation: A**, the realistic soft look, because the report is about looking like smoke at idle and at speed.
- **If the owner defers:** no code change; the sphere stays.

### Q2. Frame-time budget and the texture source

- **Budget options:** (A) keep 0.3 ms per frame at ten vehicles, measured at cap 12 and cap 48 (M-0117 criterion 5, decision 0064 point 4); (B) another target.
- **Texture options:** (A) generated in code (no asset file, deterministic test); (B) a self-authored PNG committed with licence notes.
- **Recommendation:** A for both (0.3 ms target; generated texture). Both keep the clean-room rule.
- **Owner provides:** confirm the target and the texture source.

### Q3. Custom shader, and who signs off the captures

- A `StandardMaterial` with a texture may not give the soft edge; a custom WGSL material is a second step (decision 0064, option A risk 4).
- **Recommendation:** start with `StandardMaterial`; allow a custom shader only if the captures show the edge is the problem; the owner signs the captures off (OPTS-150 Done-when).
- **Owner provides:** permission for a custom shader if needed; the sign-off.

### Q4. Should the OMSI `[smoke]` fields drive the look?

- **Recommendation: no, not now.** Their meaning is open (`docs/src/formats/text/vehicles/model_cfg.md`, Q-008, cited in the decision). Revisit after Q-008 is answered.
- **Owner provides:** confirmation.

**Index hand-off:** Q1 (realistic or stylised) and Q2 (0.3 ms target, generated texture).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Realistic: grey-white, soft, slow expansion; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: 0.3 ms per frame at ten vehicles, and a texture generated in code; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: Start with `StandardMaterial`; a custom shader only if the captures need it. The owner signs the captures off; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q4.** Decision 2027-01-02: Not now; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Swarm b08 (2027-01-02)

2027-01-02 swarm b08: blocked, the example capture, the frame time at the cap and the owner sign-off need a game run. Checked on `origin/master`: `puff_assets` still builds `Sphere::new(0.5)` (`crates/opts-exhaust/src/emit.rs:107`). The look is decided (0064 and 0099: realistic soft billboard, generated texture, 0.3 ms at ten vehicles); the code is not written. All acceptance items end in captures, a frame-time figure and the owner sign-off.
