---
id: OPTS-275
type: bug
title: "Vehicle list: long names are cut off"
status: blocked
resolution: null
priority: medium
severity: null
milestone: M-0145
epic: null
blocked_by: []
relates_to: []
commits: [fe286eca]
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-275: Vehicle list: long names are cut off

| Field | Value |
| :--- | :--- |
| **Status** | blocked: decision 0099 asks for an ellipsis with a tooltip beyond the width cap; `fe286eca` wraps the name instead, and the change needs a test run |

## Observed behaviour

Found on 2026-12-09 in the owner's screenshots: long names are cut off in the vehicle list.

Other agents work on this ticket now; its status is in-progress.

## Expected behaviour

The list width follows the longest name in the list, not a fixed width.

## Done when

- [x] A vehicle with the longest name in the list is shown in full. (met: see the swarm note of 2027-01-02)
- [x] A test fails on the parent commit of the fix, with its assertion text in the commit body (BOARD DoD 10). (met: see the swarm note of 2027-01-02)

## Decision brief (2026-12-31)

The status is in progress, and the ticket has no commit. Another agent works on it now (ticket line 24), so a second change is a duplicate risk.

### Q1. How should the list width handle long names?

- **Options**
  - A. Size the list to the longest name, with a cap. Benefit: full names for most vehicles. Cost: the panel widens at 1920x1080. Risk: overflow if the cap is too small.
  - B. Fixed width with an ellipsis and a tooltip with the full name. Benefit: stable layout. Cost: names are still cut. Risk: the owner's complaint stays.
  - C. Wrap names onto two lines. Benefit: full names, no width change. Cost: taller rows. Risk: fewer rows visible.
- **Recommendation: A with a cap, and B beyond the cap.** It meets the ticket's expected behaviour (the list width follows the longest name).
- **If the owner defers:** the other agent's work decides the behaviour.
- **Owner provides:** the cap value (a width in pixels or a maximum character count) and confirmation of A.

**Index hand-off:** Q1 (A with a cap) and a check with the agent that holds the ticket.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The list is as wide as the longest name, up to a cap; beyond it option B of the brief applies; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Swarm note

2027-01-02 swarm b10: blocked, decision 0099 asks for an ellipsis with a tooltip beyond the width cap; `fe286eca` wraps the name instead, and the change needs a test run

Done-when 1 and 2 are met by `fe286eca` (on master): the list follows its names up to 30 % and longer names wrap, so they are shown in full; the commit body records the failing assertion of `an_unbroken_long_name_fits_its_row_at_every_size`. What is left is the fallback of decision 0099, or an owner word that wrapping is enough.
