---
id: ISS-161
type: task
title: "Ground composition allocates and runs per pixel on the frame path"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0190
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-11
updated: 2026-12-27
---

# ISS-161: Ground composition allocates and runs per pixel on the frame path

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0190](../../../src/roadmap/phase-20/M-0190.md) (phase 20) |
| **Status** | open: approved 2026-12-11, not started; owner decision 2026-12-21: re-scope after a trace of the per-pixel work at tile spawn; desk research 2026-12-23, see Research below |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §1.1 item 7; §3.1 |

## Summary

`compose_tile_ground` is a per-pixel, per-layer loop that allocates `size*size*4` bytes per call (`crates/opts-bevy-ground/src/compose.rs:20-45`), run from the tile build on the frame path (`crates/opts-world-load/src/tile_ground/terrain.rs:82`).

## Owner decision (2026-12-11)

R7 approved: go ahead with ground composition off the frame thread. Scalar path first, with a Criterion bench; SIMD only if the bench shows the gain (C5 only then).

## Acceptance

- Compose bench at 256 and 512 pixels, four layers, before and after.
- Frame time at a tile spawn recorded; no regression.
- Scalar reference kept for any SIMD path.

## Research (2026-12-23)

Desk research note: [spawn cost and tile coordinator, 2026-12-23](../../../dev/research/iss157-161-170-spawn-cost-2026-12-23.md).

- Answered: `compose_tile_ground` has no game caller; the frame path calls `compose_tile_material` (`tile_ground/terrain.rs:82`), whose per-pixel CPU work is `mask_array` and `resample`. The blend is on the GPU (`ground_layers.wesl:60-63`) (§2.1-§2.3).
- Nothing from this path runs on a task pool; only the `.map` parse does (§2.2).
- Open: a runtime trace of the `terrain.material` span, and a bench of `mask_array` instead of `compose_tile_ground` (§2.4, §7).
