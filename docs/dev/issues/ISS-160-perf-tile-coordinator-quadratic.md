# ISS-160: Tile-parse coordinator: `is_known` scans the queue on every request; in-flight limit is fixed at 2

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0188](../../src/roadmap/phase-20/M-0188.md) (phase 20) |
| **Status** | approved 2026-12-11, not started (triage 2026-12-21): `is_known` is still a linear scan (`map_stream/coordinator.rs:77-81`). No owner decision needed. Game run: cold and warm timings of the three reference maps. |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §1.1 item 6; §7.2 item 3 |

## Summary

`coordinator.rs:77-81` linear scan, called from `:39-42`, quadratic for large maps. `PREFETCH_IN_FLIGHT` is 2 (`crates/opts-world-load/src/load_job.rs:25`) on a 16-thread machine. Cold-cache open item at `docs/dev/BOARD.md:320` (Köln cold about 4 s, warm 0.2 s).

## Owner decision (2026-12-11)

R6 approved: go ahead: key set for the queue lookup, in-flight prefetch limit from the logical core count.

## Acceptance

- Coordinator bench at 100, 1,000, 5,000 queued tiles shows no quadratic growth.
- In-flight limit from logical core count (`opts-hardware`), recorded.
- Cold and warm times of the three reference maps recorded (Q7).
