---
id: ISS-174
type: task
title: "C1: new crate `opts-spatial-lanes` (L2) for lane grids, arc-length tables and CSR collision"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0196
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-11
updated: 2026-12-27
---

# ISS-174: C1: new crate `opts-spatial-lanes` (L2) for lane grids, arc-length tables and CSR collision

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0196](../../../src/roadmap/phase-20/M-0196.md) (phase 20) |
| **Status** | open: approved 2026-12-11 with the traffic tick work; `crates/opts-spatial-lanes` does not exist (M-0196 not started) |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §6 C1 |

## Summary

Replaces the linear scans in `opts-traffic` (`gaps.rs:38`, `obstacles.rs:57-68`, `:88-92`) and the `HashMap` grid in `opts-collision/src/grid.rs:10-12`. Dependency-free; L2, no Bevy.


## Owner decision (2026-12-11)

C1 decided 2026-12-11: create `opts-spatial-lanes`, together with the traffic tick work (M-0185). ADR 0065 approved (Q5); the ADR file is written when the crate is created.
## Decision needed

- ADR 0065 (not yet written; proposed number).
- Obstacle pass at 5k agents, 50 obstacles, below 1 ms per step (estimate, to be set from the baseline).

## Research (2026-12-24)

[Desk research note](../../../dev/research/iss174-2026-12-24.md): the leader scan the issue names has already changed, and the remaining cost is the per-step arc samples and the obstacle-by-lane pass. Measure before creating the crate; ADR 0065 is not written.
