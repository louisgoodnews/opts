---
id: OPTS-190
type: task
title: "N2 research spike: snapshot-then-commit traffic phases"
status: done
resolution: completed
priority: critical
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-166]
commits: [f64ea7fd]
labels: []
created: 2026-12-13
updated: 2026-12-31
---

# OPTS-190: N2 research spike: snapshot-then-commit traffic phases

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | none yet: research spike, moved out of [M-0185](../../../src/roadmap/phase-20/M-0185.md) when M-0185 closed (2026-12-13) |
| **Status** | done: findings note `f64ea7fd` ([iss190-n2-spike-findings.md](../../../dev/audits/iss190-n2-spike-findings.md)) gives the breakdown and recommends no-go for N2 as specified; the owner confirmed the no-go on 2026-12-31. The hash criterion stays untested (it needs N2 code, which is not written). |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §5 N2 |
| **Supersedes** | [OPTS-166](OPTS-166-perf-n2-snapshot-commit-traffic.md), kept for history |

## Summary

Each traffic step reads an immutable snapshot, computes new states into a second array, and commits in one pass; lane changes move after the IDM pass. Partition by lane across workers with a fixed reduction order.

## Starting point (2026-12-13)

- Superseded 2026-12-13: the breakdown after the phantom-scan block skip shows `add_phantoms` at 43 to 55 % and IDM accel at 19 to 23 %. The earlier "about 2 % accel" figure was wrong for the current code. See the findings note.
- Remeasure the breakdown on current master (`5cddc00a` or later) before any N2 work. If accel is still a small share, the case for N2 is weak and the spike should say so.

## Owner decision (2026-12-11, carried over)

N2 decided 2026-12-11: research spike first, and only after `determinism-replays.md` is written (M-0184).

## Falsification

- Final-state hash identical for 1, 2, 4 and 8 workers (traffic bench, 100 steps, 5k agents, fixed seed).
- Falsified if hashes differ or speed-up at 8 workers is below 2×.

## Acceptance

- A short findings note with the remeasured steady-state breakdown and a go / no-go recommendation.
- If go: the owner creates a milestone for the implementation. This issue does not implement N2.
