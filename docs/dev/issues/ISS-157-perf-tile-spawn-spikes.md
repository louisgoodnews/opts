# ISS-157: Tile subtree spawn causes 40 to 80 ms frames: spread spawning with an entity budget

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0186](../../src/roadmap/phase-20/M-0186.md) (phase 20) |
| **Status** | approved, not started (triage 2026-12-21): no entity-count budget exists; only the time budget `FrameBudget`. Next: split the terrain step and add a per-frame entity cap. Game run: p99 frame time on the 60 s drive. |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §1.1 item 3; §5 N1 |

## Summary

The profile records 40 to 80 ms frames during a tile subtree spawn and 23 ms `propagate_parent_transforms` spikes (`docs/src/architecture/performance-profiling.md:33-36`); the doc names the fix at `:40`. The existing 8 ms streaming budget (`hybrid-streaming.md:65`) and the one-tile-per-frame rule (`load_job.rs:90-91`) are the starting point.

## Owner decision (2026-12-11)

R3 approved: go ahead with the tile spawn budget (frame ledger, C4); a visible spawn delay is accepted (Q2).

## Acceptance

- p99 and max frame time over a 60 s Spandau drive, with and without the ledger, five repetitions.
- Time to the last tile reported; growth threshold 30 % (owner, Q2, 2026-12-12).
- Spawn order deterministic for a fixed input.
