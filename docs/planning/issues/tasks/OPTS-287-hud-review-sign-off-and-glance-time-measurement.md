---
id: OPTS-287
type: task
title: "HUD review sign-off and glance-time measurement"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0064
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-287: HUD review sign-off and glance-time measurement
## Description

The HUD review sign-off and the glance-time measurement of M-0064 are open. This is a test item; the card gives no further detail.

## Done when

- [ ] The HUD review is signed off.
- [ ] The glance time is measured and recorded in the issue.

## Decision brief (2026-12-31)

**Question 1.** Who signs off the HUD review, and is the glance-time measurement a separate test or part of the usability test?

**Options**
1. *Fold it into the moderated usability test (OPTS-288).* Benefit: one set of participants; the glance time is measured while tasks run. Cost: depends on OPTS-288 being run. Risk: the usability test is itself unscheduled.
2. *A separate owner review, without participants.* Benefit: fast. Cost: the sign-off is then an opinion, not a test. Risk: it cannot meet the project's own evidence bar.
3. *Drop the glance-time measurement.* Benefit: no test needed. Cost: the UI-P13 rule (HUD at a glance) stays unmeasured. Risk: the rule has no evidence.

**Evidence**
- `docs/src/roadmap/phase-9/M-0064.md:26`: the sign-off and the glance-time measurement "belong to the usability test".
- `docs/src/roadmap/phase-9/M-0064.md:34`: quantitative glance limits "must be sourced before they become pass/fail criteria" (report-analysis §2).
- `docs/src/meta/usability-test-protocol.md` (section 2): the protocol covers the HUD at a glance; it has not been run.

**Recommendation: option 1.** Source the glance-time limits first (from `report-analysis.md` §2), then run them inside OPTS-288. Until then, record the HUD review checklist as "not signed off".

**If the owner defers:** the HUD stays in its layout matrix state (M-0071 done); no sign-off; the checklist item stays open.

**What the owner provides:** the sign-off person (name or role); approval of glance-time limits as pass/fail criteria, or a decision to report them as descriptive only.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Part of the usability test (OPTS-288), after the limits have a source; until then "not signed off"; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
