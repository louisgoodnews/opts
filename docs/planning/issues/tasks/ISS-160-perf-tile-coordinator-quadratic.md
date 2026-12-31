---
id: ISS-160
type: task
title: "Tile-parse coordinator: `is_known` scans the queue on every request; in-flight limit is fixed at 2"
status: in-progress
resolution: null
priority: critical
severity: null
milestone: M-0188
epic: null
blocked_by: []
relates_to: []
commits: [c2942f39, 95eaa2bd, 6efed867]
labels: []
created: 2026-12-11
updated: 2026-12-31
---

# ISS-160: Tile-parse coordinator: `is_known` scans the queue on every request; in-flight limit is fixed at 2

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0188](../../../src/roadmap/phase-20/M-0188.md) (phase 20) |
| **Status** | in progress: indexed coordinator lookup merged in `c2942f39` (PR #37; code `95eaa2bd`); in-flight limit and prefetch window follow the core count since `6efed867` (half the logical cores, 2 to 8); open: cold and warm times of the three maps, which need the game installation |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §1.1 item 6; §7.2 item 3 |

## Summary

`coordinator.rs:77-81` linear scan, called from `:39-42`, quadratic for large maps. `PREFETCH_IN_FLIGHT` is 2 (`crates/opts-world-load/src/load_job.rs:25`) on a 16-thread machine. Cold-cache open item at `docs/planning/BOARD.md:320` (Köln cold about 4 s, warm 0.2 s).

## Owner decision (2026-12-11)

R6 approved: go ahead: key set for the queue lookup, in-flight prefetch limit from the logical core count.

## Acceptance

- Coordinator bench at 100, 1,000, 5,000 queued tiles shows no quadratic growth.
- In-flight limit from logical core count (`opts-hardware`), recorded.
- Cold and warm times of the three reference maps recorded (Q7).

## Research (2026-12-23)

Desk research note: [spawn cost and tile coordinator, 2026-12-23](../../../dev/research/iss157-161-170-spawn-cost-2026-12-23.md).

- Answered: the linear scan is real, but the game keeps the coordinator at no more than two keys per frame (`streaming.rs:24-30`), so it is quadratic only for a direct caller such as the existing bench (§5.1-§5.2).
- Answered: FIFO order must be kept by any key set; `cancel` and `retain` must update it too (§5.3).
- Answered: `PREFETCH_IN_FLIGHT` is a constant 2, not a core count; `opts-hardware` exposes `logical_cores`, but `opts-world-load` does not depend on it (§5.4-§5.5).
- Open for the owner: the bench run, and cold and warm timings of the three maps (§5.6).
