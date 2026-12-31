---
id: ISS-177
type: task
title: "C4: new crate `opts-frame-ledger` (L2) or extension of `opts-stream-budget`"
status: backlog
resolution: null
priority: critical
severity: null
milestone: M-0199
epic: null
blocked_by: []
relates_to: []
commits: []
labels: [deferred]
created: 2026-12-11
updated: 2026-12-25
---

# ISS-177: C4: new crate `opts-frame-ledger` (L2) or extension of `opts-stream-budget`

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0199](../../../src/roadmap/phase-20/M-0199.md) (phase 20) |
| **Status** | deferred: until the N1 design is signed off (owner, 2026-12-11, `docs/src/roadmap/phase-20/M-0199.md`) |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §6 C4 |

## Summary

Work-budget ledger (N1) replacing the fixed 8 ms streaming budget and the one-tile-per-frame rule (`load_job.rs:90-91`). Audit leaves crate versus extension to the owner.


## Owner decision (2026-12-11)

C4 decided 2026-12-11: follows once the N1 design (ISS-165) is signed off, then decide.
## Decision needed

- ADR 0068 (not yet written; proposed number), recording crate or extension.
- p99 below 25 ms during streaming (estimate).

## Research (2026-12-24)

[Desk research note](../../../dev/research/iss177-2026-12-24.md): the only budget is `FrameBudget` (8 ms, one tile per frame at zero). Crate or extension depends on which systems call the ledger, and the N1 design it depends on is still missing.
