---
id: OPTS-284
type: bug
title: "Berlin Westerwaldstraße: floating cars"
status: backlog
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-284: Berlin Westerwaldstraße: floating cars
## Observed behaviour

Listed on the board as an open defect of the same report as the Köln and Ahlheim decals: cars float at Berlin Westerwaldstraße. The card gives no further detail.

## Expected behaviour

Not recorded on the card.

## Done when

- [ ] The floating cars are reproduced at the place in the report, with a screenshot.
- [ ] The cause is recorded, and the defect is fixed or dropped with a reason.

## Decision brief (2026-12-31)

The card gives no position and no screenshot. The board line puts it in the same report as OPTS-282.

### Q1. Is the floating a height-chain defect (like OPTS-276 and OPTS-280) or a placement defect?

- **Options**
  - A. Wait for the position and a screenshot, then run the terrain probe at the car's position. Benefit: decides between the ground height and the placement. Cost: a reply. Risk: none.
  - B. Assume the height chain (`docs/dev/research/iss276-280-282-ground-heights-2026-12-31.md`, section 5, which calls the chain shared but unproven). Cost: a fix for the wrong cause. Risk: medium.
  - C. Close as not reproducible after a set period. Risk: a real defect may be dropped.
- **Recommendation: A.** The research does not show that the cars' floating has the same cause.
- **If the owner defers:** the ticket stays open; no change.
- **Owner provides:** the place, the time of the report, and a screenshot.

**Index hand-off:** Q1 (position and screenshot).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Wait for position and screenshot, then probe; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
