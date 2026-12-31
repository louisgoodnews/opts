---
id: ISS-165
type: task
title: "N1: frame work-budget ledger across systems"
status: backlog
resolution: null
priority: critical
severity: null
milestone: M-0186
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-11
updated: 2026-12-27
---

# ISS-165: N1: frame work-budget ledger across systems

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0186](../../../src/roadmap/phase-20/M-0186.md) (phase 20) |
| **Status** | open: adopted by the owner 2026-12-11; no design or code yet (M-0186 not started) |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §5 N1; §6 C4 |

## Summary

Every system that spawns or computes work registers a cost class with a per-frame budget in microseconds, derived from measured p90 of recent frames; work that does not fit is queued, not dropped. Extends `opts-stream-budget` (`cap.rs`, `frame.rs`).


## Owner decision (2026-12-11)

N1 decided 2026-12-11: adopt, as the frame ledger of M-0186. Changed 2026-12-11: replaces the earlier "research spike first". C4 (ISS-177) follows once the N1 design is signed off.
## Falsification

- Falsified if p99 does not fall on the 60 s drive, or time to the last tile grows beyond the owner's threshold.
- Deterministic order from `opts-stream-budget/src/order.rs` kept.

## Research (2026-12-24)

[Desk research note](../../../dev/research/iss165-2026-12-24.md): the only budget today is the 8 ms wall-clock streaming budget, and frame times are already held in the render stats. The written design still needs the frame target, the cost classes and the p90 window.
