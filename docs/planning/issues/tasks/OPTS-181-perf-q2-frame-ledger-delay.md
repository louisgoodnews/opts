---
id: OPTS-181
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
updated: 2027-01-02
---

# OPTS-181: Owner decision Q2: generalise the streaming budget into a frame ledger, and accept a visible spawn delay?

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

Note: [iss181-2026-12-24.md](../../../dev/research/iss181-2026-12-24.md). Partly carried out: the decision is recorded, but no frame ledger exists in code (`crates/opts-stream-budget/src/frame.rs`), and the 30 % threshold has no metric yet. OPTS-177 still says C4 is deferred.

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. The decision (ledger across systems, visible spawn delay accepted, 30 % threshold) is recorded. One question is left open: how the 30 % threshold is measured.

**Evidence (verified).** The only spawn cap is `TILE_SPAWN_ENTITY_CAP = 500` (`crates/opts-stream-budget/src/frame.rs:7`). No time-to-last-tile metric exists in the code (state note §2.5, and the ticket says the same).

### Question 1. Define the metric for the 30 % rule

- **(A) Wall-clock time from the first streaming request to the last tile spawned, on a fixed flight, median of five runs** (recommended). Benefit: it is what the owner's rule describes. Cost: one span in a later build, and a reproducible flight. Risk: the flight must be the same before and after a change.
- **(B) Count of frames until the last tile.** Benefit: independent of machine speed. Cost: hides the frame duration. Risk: misleading for a slow machine.
- **(C) Keep the 30 % as a placeholder with no metric.** Risk: the rule cannot be applied to any change.

**Recommendation: (A).** **If the owner defers:** the rule stays unusable.

**Owner provides:** confirmation of the metric and the reference flight (the Spandau flight in the streaming doc).

### Question 2. Is the 30 % value still right?

The owner's decision (2026-12-12) adopted the audit's placeholder of 30 %. It is a decision, not a question; the ticket should keep it. **Owner provides:** nothing, unless the owner wants a different value after the baseline (OPTS-165).

**Evidence gaps.** The render-statistics location named in the state note (`opts-bevy-instancing/src/render_stats/frames.rs`) was not verified by me.

## Agent brief

Proposal (not a decision): [owner briefs for OPTS-181 and OPTS-184](../../../dev/research/opts-181-184-owner-briefs-2027-01-01.md).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: As OPTS-165 Q2; the fixed flight is the Spandau route; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: 30 % stays; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
