---
id: OPTS-186
type: task
title: "Owner decision Q7: measure the two other reference maps cold before any load-time decision?"
status: backlog
resolution: null
priority: critical
severity: null
milestone: M-0188
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-186: Owner decision Q7: measure the two other reference maps cold before any load-time decision?

| Field | Value |
| :--- | :--- |
| **Priority** | P0 |
| **Milestone** | [M-0188](../../../src/roadmap/phase-20/M-0188.md) (phase 20) |
| **Status** | open: owner decided 2026-12-11: measure the two other maps cold first; measurement not yet done (M-0188); recorded in `docs/src/roadmap/phase-20/M-0188.md` |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §9 question 7; §1.1 item 6 |

## Summary

Should the two other reference maps be measured cold (P0 item 6) before any load-time decision? The BOARD record covers Köln only (`docs/planning/BOARD.md:320`).

## Decision (owner, 2026-12-11)

Measure the two other reference maps cold before any load-time decision.

The options list from the audit is kept below for the record.


## Research (2026-12-24)

Note: [iss186-2026-12-24.md](../../../dev/research/iss186-2026-12-24.md). Not carried out: only Köln has a cold-cache measurement (BOARD.md:322, the issue cites :320). The method is in the protocol page §8; no run was made.

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. The decision to measure the two other reference maps cold first is recorded. No run has been made, and the agent cannot run it: the game data is on the owner's machine.

**Evidence (verified).** The only cold measurement in BOARD is Köln (about 4 s cold, 0.2 s from the cache), at `docs/planning/BOARD.md:320-322`. The two other maps are open on the same board line.

### Question 1. Which two maps, and who runs the measurement?

- **(A) The owner runs the cold protocol (§8 of the performance protocol) on two named maps**, on their machine (recommended). Benefit: the only valid run. Cost: owner time and a cold-cache procedure. Risk: a noisy machine gives false numbers; the protocol covers that.
- **(B) Defer until a later milestone.** Benefit: none. Risk: OPTS-163, 164 and 165 stay blocked.

**Recommendation: (A), with the same map set as OPTS-163.** **If the owner defers:** the load-time decisions (OPTS-163, 164, 168) cannot be taken.

**Owner provides:** the two map names and the run.

### Question 2. Which load-time decision waits on this?

The ticket says "before any load-time decision". The decisions that wait are OPTS-163 (margin), OPTS-164 and OPTS-168 (first product). **Owner provides:** confirmation that these three are the load-time decisions in scope.

**Evidence gaps.** The protocol §8 text was not read by me.

## Agent brief

Proposal for the owner, not a decision: [owner briefs for OPTS-185 and OPTS-186](../../../dev/research/opts-185-186-owner-briefs-2027-01-01.md).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The owner runs the cold protocol on Spandau and Bad Hügelsdorf, with Köln as the third map; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: OPTS-163, OPTS-164 and OPTS-168 wait for it; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
