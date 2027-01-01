---
id: OPTS-166
type: task
title: "N2: snapshot-then-commit traffic phases, bit-identical across worker counts"
status: dropped
resolution: obsolete
priority: critical
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-190]
commits: []
labels: []
created: 2026-12-11
updated: 2026-12-25
---

# OPTS-166: N2: snapshot-then-commit traffic phases, bit-identical across worker counts

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | none (moved out of M-0185 on 2026-12-13) |
| **Status** | superseded: replaced 2026-12-13 by [OPTS-190](OPTS-190-perf-n2-snapshot-commit-spike.md); kept for history |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §5 N2 |

## Summary

Each traffic step reads an immutable snapshot, computes new states into a second array, and commits in one pass; lane changes move after the IDM pass. Partition by lane across workers with a fixed reduction order.


## Owner decision (2026-12-11)

N2 decided 2026-12-11: research spike first, and only after `determinism-replays.md` is written (M-0184).
## Falsification

- Final-state hash identical for 1, 2, 4 and 8 workers (traffic bench, 100 steps, 5k agents, fixed seed).
- Falsified if hashes differ or speed-up at 8 workers is below 2×.
- Needs M-0184 determinism rules first.
