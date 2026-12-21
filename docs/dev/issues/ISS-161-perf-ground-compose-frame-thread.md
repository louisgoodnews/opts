# ISS-161: Ground composition allocates and runs per pixel on the frame path

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0190](../../src/roadmap/phase-20/M-0190.md) (phase 20) |
| **Status** | approved 2026-12-11; premise to re-check (triage 2026-12-21): `compose_tile_ground` is per pixel, but the frame path calls `compose_tile_material`, and a bench exists. Owner decision: re-scope or close. Game run: frame time at a tile spawn. |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §1.1 item 7; §3.1 |

## Summary

`compose_tile_ground` is a per-pixel, per-layer loop that allocates `size*size*4` bytes per call (`crates/opts-bevy-ground/src/compose.rs:20-45`), run from the tile build on the frame path (`crates/opts-world-load/src/tile_ground/terrain.rs:82`).

## Owner decision (2026-12-11)

R7 approved: go ahead with ground composition off the frame thread. Scalar path first, with a Criterion bench; SIMD only if the bench shows the gain (C5 only then).

## Acceptance

- Compose bench at 256 and 512 pixels, four layers, before and after.
- Frame time at a tile spawn recorded; no regression.
- Scalar reference kept for any SIMD path.
