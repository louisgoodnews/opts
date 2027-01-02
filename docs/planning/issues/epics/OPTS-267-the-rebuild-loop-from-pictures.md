---
id: OPTS-267
type: epic
title: "Epic: the rebuild loop from pictures"
status: backlog
resolution: null
priority: low
severity: null
milestone: M-0210
epic: OPTS-264
blocked_by: []
relates_to: [OPTS-265, OPTS-266]
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-267: Epic: the rebuild loop from pictures

## Description

The agent estimates the camera of a picture, renders its own vehicle from the same place, compares both and corrects the numbers: first the outline, then windows and doors, then details. Every round is recorded, so a person can follow and take over.

Similarity of pixels alone is not reliable ([research 205](../../../dev/research/blender-toolkit/205-novel-approaches.md), approach A4). Measured points such as window corners and wheel centres therefore count first.

## Done when

- [ ] The loop improves a deliberately wrong start until measured points are within an agreed distance.
- [ ] It stops by itself when it no longer improves, and says what does not match.
- [ ] A person can change a number by hand, and the agent keeps it.

## Decision brief (2026-12-31)

**Question 1: How close must the measured points be?** Done-when 1 says "within an agreed distance" and does not give the distance.
- A. Pixel distance at the picture's resolution. Benefit: simple to measure. Cost: meaning changes with picture size. Risk: different pictures pass or fail for the same vehicle.
- B. Real-world distance on the vehicle, in metres, using the scale in the reference sheet (OPTS-265). Benefit: same meaning for every picture. Cost: needs a correct scale. Risk: a wrong scale hides errors.
- C. Both, with the stricter one binding. Benefit: safe. Cost: two numbers to set.

*Recommendation: B,* because the reference sheet carries dimensions. The number itself is the owner's choice. A starting value to test is 5 cm (unverified; no measurement behind it). *If deferred:* the loop has no stop point; Done-when 1 cannot be tested.

**Question 2: When does the loop stop?** Done-when 2 says it stops "when it no longer improves" but does not define improvement.
- A. A fixed round limit. Benefit: predictable cost. Cost: may stop too early or too late. Risk: low.
- B. Improvement below a threshold for N rounds. Benefit: stops when it is done. Cost: two numbers. Risk: a flat patch of error looks like convergence.
- C. Both (B, capped by A).

*Recommendation: C,* with the numbers set by the owner. *If deferred:* no loop; no stop rule.

**Question 3: How does a person's manual number survive the loop?** Done-when 3 says the agent keeps a hand-set number.
- A. Locked parameters that the loop never changes. Benefit: simple and explicit. Cost: the person must unlock to change. Risk: stale locks.
- B. A log of overrides, with the loop allowed to propose changes. Benefit: keeps history. Cost: more code. Risk: conflicts.
- C. The agent may overwrite after review. Benefit: fewer manual steps. Cost: the person's choice can be lost. Risk: high.

*Recommendation: A.*

**Evidence read:** `OPTS-267` Description and Done-when. Not opened: research 205, approach A4 (unverified).

**Owner needs:** the distance (Q1), the stop numbers (Q2), and the override rule (Q3).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: 5 cm on the vehicle; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q2.** Decision 2027-01-02: Stop after three rounds that each improve by less than 1 %, or after 20 rounds; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q3.** Decision 2027-01-02: Hand-set parameters are locked; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
