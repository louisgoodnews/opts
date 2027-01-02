---
id: OPTS-082
type: gap
title: "There is no Credits screen"
status: done
resolution: completed
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [c782b47b]
labels: []
created: 2026-11-26
updated: 2027-01-02
---

# OPTS-082: There is no Credits screen

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-082 (Phase 4 status audit, 2026-11-26) |
| **Severity** | minor |
| **Milestone** | Phase 4 checklist item "The Game Binary" (decided 2026-11-26 on the owner's deferral; no new milestone card) |
| **Status** | done 2027-01-02: decided in [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md) |

## Problem

The main menu, loading screens and in-game HUD exist. The checklist records that there is no
Credits screen. No milestone card covers it.

## Evidence

- `grep -rl "Credits" crates --include="*.rs"` returns no file (2026-11-26).
- `docs/src/roadmap/README.md`, Phase 4 "The Game Binary" item: "there is no Credits screen".

## Next

1. Decide with the owner whether it belongs to a milestone (for example the menu work in Phase 4 or
   a later phase).
2. Write the content from the project's own credits list; do not copy text from the game installation.

## Done when

- The owner has assigned it a milestone or closed it as out of scope.
- If built: the menu opens the screen and a test covers its navigation.

## Research (2026-12-24)

Desk research: [Credits screen](../../../dev/research/iss082-2026-12-24.md). A Credits tab already exists on the Help page (commit `c782b47b`, on `master`); the owner must decide whether that suffices or a main-menu screen is wanted, and the build state is unverified.

## Decision brief (2026-12-31)

**Question 1: Is the Credits tab on the Help page enough?** A Credits tab exists on the Help page (commit `c782b47b`, on master, per ticket; build state unverified). The checklist says there is no Credits screen (`docs/src/roadmap/README.md`, Phase 4 "The Game Binary").
- A. Yes; close the item as done. Benefit: no work. Cost: no main-menu Credits. Risk: low.
- B. Add a main-menu Credits screen in the Phase 4 menu work. Benefit: matches the checklist wording. Cost: a screen and a navigation test. Risk: low.
- C. Add it in a later phase. Benefit: defers cost. Cost: the checklist stays unmet. Risk: low.

*Recommendation: A now;* reopen as B only if the owner wants the checklist wording met literally. *If deferred:* the item stays in progress; no harm.

**Question 2: Which milestone?** None is assigned. Options: attach to the Phase 4 checklist item (decided 2026-11-26), or open a new milestone. *Recommendation:* no new milestone if A is chosen.

**Content rule.** The text must come from the project's own credits list, not from the game installation (ticket; ADR-0002). This is not a decision.

**Evidence read:** `OPTS-082` Problem, Evidence and Research; `docs/dev/research/iss082-2026-12-24.md` cited by ticket, not opened.

**Owner needs:** choose A, B or C; the milestone answer (Q2).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The Credits tab on the Help page is enough; a separate screen is out of scope; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: No new milestone; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
