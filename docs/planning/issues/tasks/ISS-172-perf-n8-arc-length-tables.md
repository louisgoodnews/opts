---
id: ISS-172
type: task
title: "N8: arc-length lookup tables for lane geometry (research)"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0195
epic: null
blocked_by: []
relates_to: [ISS-238]
commits: []
labels: []
created: 2026-12-11
updated: 2026-12-27
---

# ISS-172: N8: arc-length lookup tables for lane geometry (research)

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0195](../../../src/roadmap/phase-20/M-0195.md) (phase 20) |
| **Status** | open: spike answered on desk 2026-12-27: no-go for the cumulative table; small go to cache lane samples, measured in [ISS-238](ISS-238-perf-lane-sample-cache-and-obstacle-pass.md). See "Spike answers, 2026-12-27" in the desk note |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §5 N8 |

## Summary

Each lane polyline gets a cumulative arc-length table and a 1 m sample table, so `point_at(s)` is one lookup and one interpolation. Used in `blocked_by_obstacle` and `add_phantoms` (`obstacles.rs:57-68`, `:88-112`). Estimate 5× to 20× on that pass (not measured).


## Owner decision (2026-12-11)

N8 decided 2026-12-11: research spike first, measured against the lane index of C1 (M-0196).
## Falsification

- Outputs agree to 1e-9 m; falsified if speed-up is below 3×.
- Memory per lane measured on the three maps.

## Research (2026-12-23)

Desk research note: [iss162-178-sim-data-structures-2026-12-23](../../../dev/research/iss162-178-sim-data-structures-2026-12-23.md).

- Answered: `point_at` is closed form on one line or arc; `s` is already arc length; no cumulative table exists (section 4.1).
- Stale premises: `blocked_by_obstacle` is spawn-only (`spawn.rs:26`); `gaps.rs:38` is a binary search now (section 4.2).
- Accuracy: a 1 m table on arcs has chord error about h²/(8R), so the 1e-9 m criterion cannot hold. Proposed no-go for the table; go (small) to cache per-lane sample lists (section 4.4, 4.5).
- Open for measurement: obstacle-pass split (sample build vs O(obstacles × lanes) scan); bench `traffic_obstacle_pass` in `traffic_step.rs`.
