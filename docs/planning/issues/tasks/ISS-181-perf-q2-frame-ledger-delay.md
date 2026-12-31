---
id: ISS-181
type: task
title: "Owner decision Q2: generalise the streaming budget into a frame ledger, and accept a visible spawn delay?"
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

# ISS-181: Owner decision Q2: generalise the streaming budget into a frame ledger, and accept a visible spawn delay?

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0186](../../../src/roadmap/phase-20/M-0186.md) (phase 20) |
| **Status** | open: owner decided 2026-12-11: frame ledger, a visible spawn delay is accepted; not yet in code (M-0186); recorded in `docs/src/roadmap/phase-20/M-0186.md` |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §9 question 2 |

## Summary

Is the generalisation of the streaming budget into a ledger across systems acceptable, and is a visible spawn delay (a tile popping in later) acceptable? Also the threshold for time to the last tile (audit suggests 30 % as a placeholder).

## Decision (owner, 2026-12-11)

Frame ledger across systems (N1, C4 in M-0199), with a visible spawn delay accepted. Time-to-last-tile growth threshold: 30 % (owner, 2026-12-12, the audit's placeholder value).

The options list from the audit is kept below for the record.


## Research (2026-12-24)

Note: [iss181-2026-12-24.md](../../../dev/research/iss181-2026-12-24.md). Partly carried out: the decision is recorded, but no frame ledger exists in code (`crates/opts-stream-budget/src/frame.rs`), and the 30 % threshold has no metric yet. ISS-177 still says C4 is deferred.
