---
id: ISS-184
type: task
title: "Owner decision Q5: approve ADR 0065 for the traffic index, and choose new crate or module"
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

# ISS-184: Owner decision Q5: approve ADR 0065 for the traffic index, and choose new crate or module

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0196](../../../src/roadmap/phase-20/M-0196.md) (phase 20) |
| **Status** | open: owner decided 2026-12-11: ADR 0065 approved, new crate; crate not yet created. Decision deferred: crate or module re-check after the bench of M-0196 (ADR 0065 and `opts-spatial-lanes` do not exist yet; M-0185 landed part without the crate); scope unchanged. |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §9 question 5; §6 C1 |

## Summary

Is ADR 0065 for the traffic index approved, and should `opts-spatial-lanes` be a new crate or a module of `opts-traffic-lanes`?

## Decision (owner, 2026-12-11)

ADR 0065 is approved and `opts-spatial-lanes` becomes a new crate (C1). The ADR file is written in M-0196 when that milestone starts.

The options list from the audit is kept below for the record.


## Research (2026-12-24)

Note: [iss184-2026-12-24.md](../../../dev/research/iss184-2026-12-24.md). Not carried out: ADR 0065 and `opts-spatial-lanes` do not exist, and M-0196 is still proposed. Part of the traffic speed-up landed without the crate (M-0185), so the crate-or-module question needs re-checking.
