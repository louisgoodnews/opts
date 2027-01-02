---
id: OPTS-184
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
updated: 2027-01-02
---

# OPTS-184: Owner decision Q5: approve ADR 0065 for the traffic index, and choose new crate or module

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

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. The decision to approve ADR 0065 is recorded; the open part is crate or module, which the ticket says to re-check after the M-0196 bench.

**Evidence (verified).** `crates/opts-spatial-lanes` does not exist. `crates/opts-traffic-lanes` exists (with `src`, `tests`, `Cargo.toml`). ADR 0065 is not in `docs/decisions/`. The ticket says part of the traffic speed-up landed in M-0185 without the crate.

### Question 1. Crate or module?

- **(A) Module first, in `opts-traffic-lanes`** (recommended). Benefit: no new crate until a bench needs one; the speed-up already lives there. Cost: a later move if a separate crate is needed. Risk: low.
- **(B) New crate `opts-spatial-lanes`, as decided on 2026-12-11.** Benefit: follows the decision. Cost: a new L2 crate and its ADR before evidence. Risk: an unneeded cut.

**Recommendation: (A), revisited after the bench.** **If the owner defers:** nothing is built; the ADR stays unwritten until the milestone starts.

**Owner provides:** confirmation that the 2026-12-11 crate decision may be re-checked after the bench.

### Question 2. When is ADR 0065 written?

The ticket says in the milestone that creates the crate or module. **Recommendation:** that rule stands. **Owner provides:** nothing.

**Evidence gaps.** The content of `opts-traffic-lanes` was not reviewed file by file.

## Agent brief

Proposal (not a decision): [owner briefs for OPTS-181 and OPTS-184](../../../dev/research/opts-181-184-owner-briefs-2027-01-01.md).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Module first in `opts-traffic-lanes`; a crate only after the bench. This replaces "new crate" of 2026-12-11; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: ADR 0065 is written when a crate is created; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
