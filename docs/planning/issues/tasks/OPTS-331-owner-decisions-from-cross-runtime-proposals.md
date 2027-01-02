---
id: OPTS-331
type: task
title: "Owner decisions from the cross-runtime proposals (CLAUDE.md touch rule, budget target, Anima metering)"
status: done
resolution: completed
priority: medium
severity: null
milestone: null
epic: OPTS-326
blocked_by: []
relates_to: [OPTS-328, OPTS-329, OPTS-330]
commits: [d8827369]
labels: [decision, research]
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-331: Owner decisions from the cross-runtime proposals (CLAUDE.md touch rule, budget target, Anima metering)
## Description

The proposals in [cross-runtime-proposals-2026-12-31.md](../../../dev/research/cross-runtime-proposals-2026-12-31.md) need three decisions that only the owner can take (CLAUDE.md §11):

1. Whether the post-restore touch rule in CLAUDE.md §1 and §4 may change once OPTS-328 has measured the run-time fixture lookup.
2. Which time target the predicted-cost budget of OPTS-329 must meet (time-to-last-tile threshold, frame target per `performance-measurement-protocol.md` §6).
3. Whether Anima steps are metered at all before the runtime exists (OPTS-330).

## Done when

- [x] Each of the three questions has a recorded answer with the date, or is marked as not decided.

## Agent brief

Proposal, not a decision: [owner briefs for OPTS-240, OPTS-323 and OPTS-331](../../../dev/research/opts-240-323-331-owner-briefs-2027-01-01.md) (2027-01-01).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Keep the rule until OPTS-328 has a measurement. No rule text changes now; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: 60 fps on high and 30 fps on low settings, and at most 30 % growth of the time to the last tile; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q3.** Decision 2027-01-02: No. The step budget of the specification stays the rule; metering waits for the runtime; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
