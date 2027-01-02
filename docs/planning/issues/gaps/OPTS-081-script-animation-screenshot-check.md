---
id: OPTS-081
type: gap
title: "In-game screenshot check of script-driven animation (SD200) is not done"
status: backlog
resolution: null
priority: low
severity: minor
milestone: M-0045
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-11-26
updated: 2027-01-02
---

# OPTS-081: In-game screenshot check of script-driven animation (SD200) is not done

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-081 (Phase 4 status audit, 2026-11-26) |
| **Severity** | minor |
| **Milestone** | [M-0045](../../../src/roadmap/phase-4/M-0045.md) Script-Driven Vehicle Animation, Lights and Doors |
| **Status** | open: the SD200 screenshot comparison has not been run; only a desk note exists ([research note](../../../dev/research/iss081-2026-12-24.md)) |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |

## Problem

The animation, visibility, lights, triggers, hot-spots and `delay` damping are done. The one open
item is the in-game screenshot check against OMSI for the SD200 (it needs an interactive run and the
axis rules from the screenshots). The checklist used to list `delay` as open too; the code and tests
show it is done (`crates/opts-bevy/src/vehicle_anim.rs:22`, `crates/opts-bevy/src/vehicle_anim/delay_tests.rs`).

## Evidence

- `docs/src/roadmap/phase-4/M-0045.md:7`: "open: in-game screenshot check (needs an interactive run)".
- `docs/planning/BOARD.md`: "Script-driven animation: SD200 screenshot check" still open.

## Next

1. Run the SD200 in the game and take the screenshots at the same positions as the OMSI reference
   (reference images are the owner's, not extracted from the installation).
2. Compare the axis rules for the doors and the lights; record the result in M-0045.

## Done when

- The screenshot comparison is recorded in M-0045 with the positions and the result.
- Any axis rule that differs has a fix with a test, or a recorded decision.

## Research (2026-12-24)

Desk research: [in-game screenshot check of SD200 animation](../../../dev/research/iss081-2026-12-24.md). Only the OMSI screenshot comparison is open; the axis rules and the `delay` units are still recorded as unverified in the docs.

## Decision brief (2026-12-31)

**Question 1: How is the SD200 screenshot check done?** The only open item is a comparison against OMSI reference screenshots at the same positions. The check needs an interactive game run. The axis rules and the `delay` units are not verified (ticket).
- A. The owner runs the game at the listed positions and compares with owner-supplied reference screenshots. Benefit: closes the item with real evidence. Cost: owner time and a game run. Risk: low.
- B. Accept the desk review and close, noting the axis rules as unverified. Benefit: closes now. Cost: the check is not done. Risk: an axis error stays hidden.
- C. Drop the check; keep the tests as they are. Benefit: no cost. Cost: a real check is lost. Risk: medium.

*Recommendation: A.* The agent can prepare the list of positions now (the decision memo's first step). Reference images must be the owner's, not extracted from an installation (ticket). *If deferred:* M-0045 stays open, and the board item stays open.

**Evidence read:** `OPTS-081` Problem, Next and Research; the memo entry in `docs/dev/research/decision-memos-2026-12-27.md` (section B). `docs/src/roadmap/phase-4/M-0045.md:7` cited by ticket; not opened.

**Owner needs:** a game run on a machine with the game; reference screenshots from the owner's own copy; the choice among A, B or C.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The owner compares the listed positions with their own reference screenshots; an agent prepares the list; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
