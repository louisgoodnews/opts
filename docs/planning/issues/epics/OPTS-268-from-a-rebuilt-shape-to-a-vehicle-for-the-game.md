---
id: OPTS-268
type: epic
title: "Epic: from a rebuilt shape to a vehicle for the game"
status: backlog
resolution: null
priority: low
severity: null
milestone: M-0210
epic: OPTS-264
blocked_by: []
relates_to: [OPTS-266]
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-268: Epic: from a rebuilt shape to a vehicle for the game

## Description

A good-looking shape is not yet a vehicle. It also needs materials and glass, mirrors, lamps, simpler versions for the distance, collision shapes, moving doors and wheels, seats and standing places, a cockpit with switches, and the full-size data that the simulation uses.

The parts of OPTS-266 carry this with them where possible, so that a door is also a door for the game.

## Done when

- [ ] The export passes the asset checks of the local CI.
- [ ] The vehicle drives in OPTS; doors, wheels, lamps and seats work.
- [ ] The triangle and texture budget of the strategy is met.

## Decision brief (2026-12-31)

**Question 1: Where does the triangle and texture budget come from?** Done-when 3 refers to "the triangle and texture budget of the strategy". The ticket gives no number. I did not find a number in the ticket; I did not check the strategy files for one (unverified).
- A. Derive the budget from the frame target (60 fps high, 30 fps low; decision memo item 185, `docs/dev/research/decision-memos-2026-12-27.md`) and a measured scene. Benefit: tied to the game's performance. Cost: a measurement first. Risk: the number is a guess until measured.
- B. Reuse an existing OPTS vehicle or scenery budget, if one exists (unverified). Benefit: no new number. Cost: may not fit a bus. Risk: wrong scale.
- C. No budget; only a regression check against the first exported vehicle. Benefit: no guesswork. Cost: Done-when 3 is not testable. Risk: heavy assets unnoticed.

*Recommendation: A,* with the owner approving the numbers. *If deferred:* Done-when 3 stays untestable.

**Question 2: Is full-size simulation data part of "for the game"?** The Description lists it. The drive test in Done-when 2 needs doors, wheels, lamps and seats only.
- A. Yes, required now. Cost: high. Risk: the epic grows.
- B. Later, as its own epic. Cost: a partly playable bus. Risk: low.
- C. Only the fields the drive test uses. Cost: low. Risk: low.

*Recommendation: C for the first slice, B for the rest.* *If deferred:* the epic stays in backlog.

**Evidence read:** `OPTS-268` Description and Done-when.

**Owner needs:** the budget numbers (Q1) and the scope choice (Q2).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The budget is derived from 60 and 30 fps and a measured scene; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q2.** Decision 2027-01-02: First slice: only the fields the drive test uses; the rest follows option B; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
