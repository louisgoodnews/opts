---
id: OPTS-189
type: task
title: "Owner decision Q10: accept a slightly delayed mirror picture (N7) to save CPU?"
status: blocked
resolution: null
priority: high
severity: null
milestone: M-0187
epic: null
blocked_by: []
relates_to: []
commits: [8e925e37]
labels: []
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-189: Owner decision Q10: accept a slightly delayed mirror picture (N7) to save CPU?

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0187](../../../src/roadmap/phase-20/M-0187.md) (phase 20) |
| **Status** | blocked: the visual check of the delayed mirror picture, moving and turning, needs a game run. |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §9 question 10; §5 N7 |

## Summary

Is the owner willing to accept a slightly delayed picture of mirrors (N7 reprojection) to save CPU?

## Decision (owner, 2026-12-11)

A slightly delayed mirror picture via reprojection (N7) is accepted, provided it is checked visually against the noise floor (M-0187).

The options list from the audit is kept below for the record.


## Research (2026-12-24)

Note: [iss189-2026-12-24.md](../../../dev/research/iss189-2026-12-24.md). Not carried out: there is no reprojection code (`reproject` finds nothing in `crates/`). The decision accepts the idea, subject to a visual check in M-0187; OPTS-171 and M-0187 read differently on whether N7 is to be built.

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. The owner accepted a slightly delayed mirror picture on 2026-12-11, subject to a visual check. The slower refresh is in code (OPTS-180). What is open is the visual check.

**Evidence (verified).** The slower refresh is in `crates/opts-light-quality/src/ladder.rs:6-7` and the ambient cadence in `crates/opts-bevy/src/mirrors/ambient/mod.rs:131` (see OPTS-180). No reprojection code exists (OPTS-189 note; OPTS-171 brief).

### Question 1. Keep the slower refresh, or go further?

- **(A) Keep the slower refresh, after a visual check** (recommended). Benefit: already in code. Cost: up to three frames of delay at level 1. Risk: a stale picture at speed.
- **(B) Revert to full refresh.** Benefit: no visible delay. Cost: the CPU saving is lost. Risk: none for the picture.
- **(C) Add reprojection** (OPTS-171). Not for this decision; it needs its own measurement.

**Recommendation: (A), with the check covering rotation and translation** (the plane warp in OPTS-171 is exact only for rotation; this check applies to the refresh as well). **If the owner defers:** the current state stays.

**Owner provides:** the visual check against the noise floor of the shadow test, at full rate and at level 1, moving and turning.

### Question 2. Which written rule governs the mirror picture?

OPTS-189 and OPTS-171 say different things (the OPTS-189 note). **Owner provides:** one line in M-0187 naming the accepted delay and the check.

**Evidence gaps.** The noise-floor figure is not in the ticket; the owner provides it.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Keep the slower refresh, after a check that covers rotation and translation; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: The rule of OPTS-171 Q2 goes into M-0187; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).

## Swarm b08 (2027-01-02)

2027-01-02 swarm b08: blocked, the visual check of the delayed mirror picture, moving and turning, needs a game run. The question is answered (2026-12-11; decision [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md), Q1 and Q2), the slower refresh is in code (`8e925e37`), and the rule of Q2 is now written in [M-0187](../../../src/roadmap/phase-20/M-0187.md). The acceptance is subject to a visual check (Q1), which is not done.
