---
id: OPTS-185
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
updated: 2027-01-02
---

# OPTS-185: Owner decision Q6: frame target for 60 fps versus 30 fps on the lower settings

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

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. The target values are decided (60 fps on high settings, 30 fps on low). One question remains: which setting picks the target.

**Evidence (verified).** The governor has one target constant: `DEFAULT_TARGET_FPS = 60`, `MIN_TARGET_FPS = 30`, `MAX_TARGET_FPS = 240` (`crates/opts-light-quality/src/governor/constants.rs:4-8`). Nothing maps a high or low setting to a target. The quality ladder has levels 0 to 5 (`crates/opts-light-quality/src/ladder.rs`).

### Question 1. Which setting chooses 60 or 30 fps?

- **(A) An explicit frame-target setting** with two defaults, 60 on high and 30 on low (recommended). Benefit: the user sees the target; the constants already cover 30 to 240. Cost: a settings entry and its text in two languages. Risk: a user sets 60 on low settings and the governor degrades more.
- **(B) Tie it to the ladder level** (level 0 to 1 gives 60, the rest 30). Benefit: no new setting. Cost: the ladder describes degradation, not the user's choice, so the mapping is indirect. Risk: confusing.
- **(C) Tie it to a named graphics preset** (if one exists; not checked by me). Benefit: matches "high" and "low". Cost: a preset model. Risk: unverified.

**Recommendation: (A).** **If the owner defers:** the governor keeps its single target of 60 on every setting, so low settings may degrade more often.

**Owner provides:** the choice of the setting (A, B or C).

**Evidence gaps.** Whether a named preset exists (option C) is not verified.

## Agent brief

Proposal for the owner, not a decision: [owner briefs for OPTS-185 and OPTS-186](../../../dev/research/opts-185-186-owner-briefs-2027-01-01.md).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The existing target-fps setting carries the value through the profiles: `performance` 30, `balanced` and `quality` 60; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
