---
id: OPTS-161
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
updated: 2027-01-02
---

# OPTS-161: Ground composition allocates and runs per pixel on the frame path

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

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket, the linked notes and a code check. Nothing here is decided; the owner chooses. No build or game run was done.

**Premise check.** The ticket's target, `compose_tile_ground`, is not on the frame path. Its callers are the library re-export, its own tests and the `ground_compose` bench only (grep of `crates/`: `opts-bevy-ground/src/{lib,compose,tests}.rs`, `opts-benchmark/benches/ground_compose.rs`). The frame path calls `compose_tile_material` at `crates/opts-world-load/src/tile_ground/terrain.rs:82`, inside the `terrain.material` span at `terrain.rs:57` (both verified). Per the 2026-12-31 state note (`docs/dev/research/perf-backlog-state-2026-12-31.md`, §2.2, second-hand), `terrain.material` is mostly DDS mask decode plus `mask_array` resample, both on the main thread.

### Question 1. Which function should the acceptance bench measure, and is the ticket's target still right?

- **(A) Keep as written:** bench `compose_tile_ground` at 256 and 512 px. Benefit: no re-scope. Cost: it measures code the game never runs. Risk: the bench can show a gain while the frame is unchanged.
- **(B) Re-scope to the real path:** first split `terrain.material` into `read_masks` and `mask_array` in a trace, then bench `mask_array` only if resample is the larger part. Benefit: the bench measures what the game runs. Cost: one owner trace run and a one-line span in a later build; ticket text changes. Risk: low.
- **(C) Close as no-go:** the measured cost does not cause spikes. Per the state note (second-hand from `docs/src/architecture/streaming-performance.md` §9), `terrain.material` was 214 ms over 55 Spandau tiles (mean about 3.9 ms, max 16 ms), and no frame was above 37 ms after step 2. Benefit: no work. Cost: a throughput share of the terrain stage stays (about 23 % per the state note). Risk: a later map with denser terrain.

**Recommendation: (B), trace first.** If the trace shows that resample is not the larger part, choose (C). Reason: the ticket's own acceptance cannot be met by the function it names.

**If the owner defers:** nothing regresses; the ticket stays in backlog, and the frame data already shows no spike on the reference flight.

**Owner provides:** a choice between B and C, and one trace run on the owner's machine with the split span once it exists.

### Question 2. May any of the ground work leave the main thread?

- **(A) Move `read_masks` and `mask_array` to the pool**, keep image and material creation on the main thread. Benefit: less main-thread time per tile. Cost: data hand-off and a pool task per tile. Risk: a small throughput gain that no frame shows.
- **(B) Keep all of it on the main thread.** Benefit: no new concurrency. Risk: the throughput cost stays.

**Recommendation: (B) until the trace shows the decode or resample is large.** The state note says image and material creation must stay on the main thread (`streaming-performance.md` §9), so only the two inner steps are candidates. The ticket's "move the compose step to the pool" should be re-worded to name those two steps (state note step 3).

**If the owner defers:** no change; the cost stays on the main thread as it is today.

**Owner provides:** nothing beyond Question 1's trace.

**Evidence and gaps.** Verified: `compose.rs:20` (the function), `terrain.rs:57` and `:82`. Not verified by me: `mask_array` at `ground.rs:78` (the state note cites it; my grep in the two paths I tried did not find `fn mask_array`). Benches: no `mask_array` bench exists (state note, §2.2).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Trace `read_masks` and `mask_array` first; bench `mask_array` only if resampling is the larger part; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: Ground work stays on the main thread until the trace shows a large inner step; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
