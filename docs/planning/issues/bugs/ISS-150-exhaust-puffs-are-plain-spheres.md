---
id: ISS-150
type: bug
title: "Exhaust puffs are plain grey spheres, not smoke"
status: in-progress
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
updated: 2026-12-25
---

# ISS-150: Exhaust puffs are plain grey spheres, not smoke

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | [M-0117](../../../src/roadmap/phase-11/M-0117.md) |
| **Status** | in progress: decision 0064 (soft billboard, option A) accepted 2026-12-21 (proposal `dbd36807`); no code yet, game capture and frame-time check to do |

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
