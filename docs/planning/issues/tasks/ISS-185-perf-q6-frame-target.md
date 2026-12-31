---
id: ISS-185
type: task
title: "Owner decision Q6: frame target for 60 fps versus 30 fps on the lower settings"
status: backlog
resolution: null
priority: critical
severity: null
milestone: M-0183
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-11
updated: 2026-12-27
---

# ISS-185: Owner decision Q6: frame target for 60 fps versus 30 fps on the lower settings

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0183](../../../src/roadmap/phase-20/M-0183.md) (phase 20) |
| **Status** | open: owner decided 2026-12-11: 60 fps on high settings, 30 fps on low; not yet in code; recorded in `docs/src/roadmap/phase-20/M-0183.md` |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §9 question 6; §7.4 |

## Summary

Which frame target applies to 60 fps and to 30 fps on the lower settings? Needed before any frame target in §7.4 is a pass or fail rule.

## Decision (owner, 2026-12-11)

Frame target: 60 fps on high settings, 30 fps on low settings.

The options list from the audit is kept below for the record.


## Research (2026-12-24)

Note: [iss185-2026-12-24.md](../../../dev/research/iss185-2026-12-24.md). Not carried out in code: the governor takes one target (`crates/opts-light-quality/src/governor/constants.rs:4-8`) and nothing maps high or low settings to it. The protocol page records the decision but is not accepted.
