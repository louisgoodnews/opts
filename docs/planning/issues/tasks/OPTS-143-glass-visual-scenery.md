---
id: OPTS-143
type: task
title: "Visual check: scenery facade with glass windows at street level, with and without AO"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0176
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-05
updated: 2027-01-02
---

# OPTS-143: Visual check: scenery facade with glass windows at street level, with and without AO

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0176](../../../src/roadmap/phase-12/M-0176.md) |
| **Status** | decided 2026-12-27 by the agent (decision 0085): one facade near the bus route, captured with and without AO, facade picked in the game run. Open: the capture and the owner's look. |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |

## Problem

The glass copies on scenery objects (OPTS-140) have no visual check. A building with glass windows, seen from the street.

## Story 3.1: the view

- [ ] Find a building facade with glass windows near the bus route (the map's scenery objects). Verified by: a screenshot with the windows in view.
- [ ] Compare AO on and off on the window crop. Verified by: the numbers in the issue.

## Story 3.2: sign-off

- [ ] The owner's look before closing. Verified by: the owner's answer.

## Done when

- All stories above are checked, the owner has looked, and the gates pass.

## Research (2026-12-24)

Desk note: [../research/iss143-2026-12-24.md](../../../dev/research/iss143-2026-12-24.md). Covers the scenery glass copy path and the options for a facade check. The facade choice and the capture stay open.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Story 3.1, 3.2 (read); status line (read), which says decision 0085 was taken "by the agent" on 2026-12-27. Decision record `docs/decisions/0085-iss143-one-facade-near-the-route.md` (read in part: status accepted; "Decided by: the decision agent, under the owner's delegation of 2026-12-27"). Decision memo section A (read).

Open questions: 2.

### Q1. Confirm the facade decision (0085, option A: one facade near the route), made under a delegation.

- **(a) Confirm option A; the owner's delegation stands.** Benefit: the check can run. Cost: none. Risk: one facade may not be representative.
- **(b) Ask for two facades (option B).** Benefit: less risk of a single bad case. Cost: double the capture time. Risk: low.
- **(c) Test image only (option C).** Not recommended: the memo says it makes the check useless.
- **Recommendation: (a)**, with the facade picked in the game run and recorded with its position. **If deferred:** the ticket stays open; the check does not run.
- **Owner needs to provide:** a confirmation that the 2026-12-27 delegation still stands (the ticket cannot tell the agent whether it does).

### Q2. Owner's look at the with-AO and without-AO capture.

- **Recommendation:** the owner looks once the capture exists. **If deferred:** the ticket stays open.
- **Owner needs to provide:** the look.

### Decision order for this ticket
Q1: the delegation question is the one that matters.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Confirm decision 0085: one facade near the route, recorded with its position; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Look at the captures once they exist; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
