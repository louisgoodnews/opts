---
id: ISS-157
type: task
title: "Tile subtree spawn causes 40 to 80 ms frames: spread spawning with an entity budget"
status: in-progress
resolution: null
priority: critical
severity: null
milestone: M-0186
epic: null
blocked_by: []
relates_to: []
commits: [a7bfeb65]
labels: []
created: 2026-12-11
updated: 2026-12-25
---

# ISS-157: Tile subtree spawn causes 40 to 80 ms frames: spread spawning with an entity budget

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0186](../../../src/roadmap/phase-20/M-0186.md) (phase 20) |
| **Status** | in progress: entity cap per streaming frame merged in `a7bfeb65` (PR #38); measurement and game check open |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §1.1 item 3; §5 N1 |

## Summary

The profile records 40 to 80 ms frames during a tile subtree spawn and 23 ms `propagate_parent_transforms` spikes (`docs/src/architecture/performance-profiling.md:33-36`); the doc names the fix at `:40`. The existing 8 ms streaming budget (`hybrid-streaming.md:65`) and the one-tile-per-frame rule (`load_job.rs:90-91`) are the starting point.

## Owner decision (2026-12-11)

R3 approved: go ahead with the tile spawn budget (frame ledger, C4); a visible spawn delay is accepted (Q2).

## Acceptance

- p99 and max frame time over a 60 s Spandau drive, with and without the ledger, five repetitions.
- Time to the last tile reported; growth threshold 30 % (owner, Q2, 2026-12-12).
- Spawn order deterministic for a fixed input.

## Research (2026-12-23)

Desk research note: [spawn cost and tile coordinator, 2026-12-23](../../../dev/research/iss157-161-170-spawn-cost-2026-12-23.md).

- Answered: spawn paths and the budget's coverage (FrameBudget is checked per step and per object, not inside a step; the one-tile-per-frame citation `load_job.rs:90-91` is stale, the rule is at `tile/streaming.rs:161-163`); a cap belongs in `opts-stream-budget/src/frame.rs` (§3.1-§3.3).
- Open: which step causes the 40 to 80 ms frame and the recording/apply split. Needs a Spandau trace on an idle machine (owner, §3.4, §6).
- Note: a single NF6D object can spawn about 1,500 entities, so an object-level cap is not enough; the cap must count parts (§3.2).
