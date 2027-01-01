---
id: OPTS-188
type: task
title: "Owner decision Q9: write `determinism-replays.md` before N2 and C5?"
status: done
resolution: completed
priority: critical
severity: null
milestone: M-0184
epic: null
blocked_by: []
relates_to: []
commits: [b6e2a4aa, 64c0bbdd]
labels: []
created: 2026-12-11
updated: 2026-12-31
---

# OPTS-188: Owner decision Q9: write `determinism-replays.md` before N2 and C5?

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0184](../../../src/roadmap/phase-20/M-0184.md) (phase 20) |
| **Status** | done: decided 2026-12-11; page written 2026-12-12 (`b6e2a4aa`, `docs/src/architecture/determinism-replays.md`), ADR 0070 accepted 2026-12-13 (`64c0bbdd`), binding ([research note](../../../dev/research/iss188-2026-12-24.md)) |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §9 question 9; §8 |

## Summary

Should `docs/src/architecture/determinism-replays.md` be written before N2 (order change) and C5 (float path change)? The page is a stub.

## Decision (owner, 2026-12-11)

Write `docs/src/architecture/determinism-replays.md` first, as a prerequisite for N2 and C5 (M-0184).

The options list from the audit is kept below for the record.


## Research (2026-12-24)

Note: [iss188-2026-12-24.md](../../../dev/research/iss188-2026-12-24.md). Carried out: `docs/src/architecture/determinism-replays.md` exists (written 2026-12-12) and ADR 0070 makes its rules binding. Open: three stale citations on the page and the replay format (ADR 0071, proposed).
