---
id: OPTS-060
type: bug
title: "Barriers at Falkensee Bahnhof are turned wrongly"
status: in-progress
resolution: null
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [89c0025f]
labels: []
created: 2026-11-24
updated: 2027-01-02
---

# OPTS-060: Barriers at Falkensee Bahnhof are turned wrongly

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-060 (local register: [issues-2026-11-18](../../../audit/issues-2026-11-18.md)) |
| **Severity** | major (player) |
| **Milestone** | to be triaged |
| **Status** | in progress: Falkensee crossing arms turned 90 degrees (`89c0025f`, test in `tile/tests.rs`); the fails-on-parent result is not recorded and one game check is open (triage 2026-12-21). |

## Problem

The level-crossing barriers at Falkensee Bahnhof are oriented wrongly: they cross the pedestrian
way instead of the road. Reported by the project lead; no reproduction or screenshot is stored in
the repo.

## Next

1. Reproduce at Falkensee Bahnhof: record which barrier objects are affected and their placement
   relative to the road and the pedestrian way.
2. Compare with the Spandau barriers (OPTS-059), which may share the same arm object and its
   orientation rule (`origin_from_mesh`, anim rotation).
3. Fix the placement or the orientation rule, with a test that the arms span the road, and record
   the cause.

## Done when

- The cause is named with the object and the orientation values.
- A fix is merged with a test that fails without it.

## Decision brief (2026-12-31)

### Q1. Is the 90-degree turn of the Falkensee arms the right orientation?

- **Options**
  - A. Accept the fix in `89c0025f` after one game check at Falkensee Bahnhof. Benefit: closes the ticket. Cost: one run. Risk: low.
  - B. Compare with the Spandau barriers (OPTS-059, not in this group) first, and use the same rule. Benefit: one orientation rule for both stations. Cost: a second ticket's research. Risk: the two stations may differ.
  - C. Reopen the cause analysis (`origin_from_mesh`, anim rotation; ticket lines 37-41). Cost: time. Risk: low.
- **Evidence:** the ticket names `89c0025f` and a test in `tile/tests.rs`. Neither was verified in this pass; the commit is not re-checked.
- **Recommendation: A, and record the parent-commit test failure (BOARD DoD 10).** If the game shows the arms still wrong, go to B.
- **If the owner defers:** the fix stays on `master`, unchecked in game.
- **Owner provides:** one screenshot or a game check at Falkensee Bahnhof; the fails-on-parent result (or its omission) for the commit body.

**Index hand-off:** Q1 (one game check).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Accept the fix in `89c0025f` after one game check at Falkensee Bahnhof, and record the parent-commit test failure; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
