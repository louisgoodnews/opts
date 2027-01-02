---
id: OPTS-142
type: task
title: "Visual check: train windows from a platform, with and without AO"
status: blocked
resolution: null
priority: medium
severity: null
milestone: M-0176
epic: null
blocked_by: []
relates_to: []
commits: [efe570e2]
labels: []
created: 2026-12-05
updated: 2027-01-02
---

# OPTS-142: Visual check: train windows from a platform, with and without AO

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0176](../../../src/roadmap/phase-12/M-0176.md) |
| **Status** | blocked: the train-window capture needs a game run, then the owner's look |

## Problem

The glass copies on trains (OPTS-139) have no visual check. A train window seen from a platform, with AO on and off.

## Story 2.1: the view

- [ ] Find a train on a track near a platform (`traffic.dump` lists the rail agents, if they are in it, otherwise the rail AI pool). Verified by: a screenshot with a train window in view.
- [ ] Compare AO on and off, the window crop. Verified by: the numbers in the issue.

## Story 2.2: sign-off

- [ ] The owner's look before closing. Verified by: the owner's answer.

## Done when

- All stories above are checked, the owner has looked, and the gates pass.

## Research (2026-12-24)

Desk note: [../research/iss142-2026-12-24.md](../../../dev/research/iss142-2026-12-24.md). Covers the train store path and the shared vehicle rule. No train capture was possible from desk research, so the view and the crop stay open.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Story 2.1, 2.2 and Research (read). Priority P2.

Open questions: 2.

### Q1. Is a train window check required for M-0176, or can the desk result stand?

The research says no train capture was possible from desk research. The check needs a train on a track near a platform, with AO on and off.

- **(a) Require the capture; agent finds the train in a game session (rail agents in `traffic.dump`, or the rail AI pool).** Benefit: a real measurement. Cost: one game session, possibly more if no train is near a platform. Risk: a train may not be visible from a platform at all.
- **(b) Accept the desk result and the paired method from OPTS-141 as the check for trains, and close the window check as "not in the route".** Benefit: fast. Cost: trains are not measured. Risk: medium, if the window material differs.
- **Recommendation: (a)**, but time-boxed to one session; if no train is near a platform, fall back to (b) and say so. **If deferred:** the ticket stays open at P2; OPTS-140's checklist still has it.
- **Owner needs to provide:** the game session; and the choice of fallback (b) if the capture fails.

### Q2. Owner's look before closing.

- **Recommendation:** the owner looks at the pair once Q1 gives a result. **If deferred:** the ticket stays open.
- **Owner needs to provide:** the look.

### Decision order for this ticket
Q1.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Require the train capture, limited to one session; then the desk result stands, and the ticket says so; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Look at the capture once it exists; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

2027-01-02 swarm b07: blocked, Story 2.1 needs a game run with a train near a platform (one session, decision 0099, OPTS-142 Q1), then the owner's look
