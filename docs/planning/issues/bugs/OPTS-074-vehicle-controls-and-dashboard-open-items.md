---
id: OPTS-074
type: bug
title: "Vehicle controls, start procedures and dashboard displays: open items"
status: blocked
resolution: null
priority: high
severity: major
milestone: M-0141
epic: null
blocked_by: []
relates_to: []
commits: [c3d6f406]
labels: []
created: 2026-11-26
updated: 2027-01-02
---

# OPTS-074: Vehicle controls, start procedures and dashboard displays: open items

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-074 (Phase 4 status audit, 2026-11-26) |
| **Severity** | major (player; the driver's workplace) |
| **Milestone** | [M-0141](../../../src/roadmap/phase-4/M-0141.md) Vehicle Controls and Systems; dashboards also [M-0100](../../../src/roadmap/phase-4/M-0100.md) |
| **Status** | blocked: the visual acceptance, screenshots and golden images of the NG272, HH109 and NF6D boards need a game run |

## Problem

Most of the driver's workplace works, and the checklist group is now marked in progress. The open
items recorded on the two milestone cards are:

- M-0141: a per-vehicle key-to-trigger override table for vehicles whose scripts use other names
  (documented); host inputs the start procedures need (ignition, interlocks, brake pressure, fuel,
  doors closed) fed or owned correctly; hover feedback; start tests for the families the card lists
  as open. The 2026-10-25 slice says the cold-start families start; the card's own list of open
  items is not closed.
- M-0100: visual acceptance of the NG272, HH109 and NF6D boards; the HH109's large destination text
  (marked unsure); golden images; the argument semantics E2 and E3; the corpus count; the frame budget.

## Evidence

- `docs/src/roadmap/phase-4/M-0141.md:7` (status line) and line 57 (host inputs, override table).
- `docs/src/roadmap/phase-4/M-0100.md:7`: "Open: the visual acceptance of the boards of the NG272,
  HH109 and NF6D, ... still open: the HH109's big destination text, golden images, E2/E3, the corpus
  count, the frame budget".
- Destination boards show line and destination: commits `fb1b9910` and `5adadbdc` (git log).

## Next

1. Take the M-0141 open list item by item; for each, a test or a recorded decision.
2. Visual check of the NG272, HH109 and NF6D boards in the game; record golden images.
3. Decide E2/E3 and the frame budget for the boards; record the corpus count.

## Done when

- Every open item on M-0141 and M-0100 has a test, a screenshot record, or a decision in its card.
- The Phase 4 checklist line for the controls names only what is still open.

## Research (2026-12-24)

Desk research: [vehicle controls, start procedures and dashboards: open items](../../../dev/research/iss074-2026-12-24.md). Most open items need a test or a recorded decision rather than a game run; no per-vehicle override table exists, and the board checks, E2/E3 and the frame budget need owner references and decisions.

## Decision brief (2026-12-31)

### Q1. Build the per-vehicle key-to-trigger override table?

- **Options**
  - A. Build the table now. Benefit: vehicles whose scripts use other names start. Cost: a data format and a reader. Risk: scope growth; no vehicle in the repo needs it yet.
  - B. Document the limit and close the item until a vehicle needs it. Benefit: no cost. Cost: one family may stay unstartable. Risk: low.
  - C. Defer to M-0141 with a named trigger (the first vehicle that fails). Benefit: evidence-driven. Risk: low.
- **Evidence:** the ticket cites `docs/src/roadmap/phase-4/M-0141.md:7` and `:57` (**unverified here**); research `docs/dev/research/iss074-2026-12-24.md` says no override table exists (not re-read).
- **Recommendation: C.** No vehicle in the evidence needs it.
- **Owner provides:** a choice; a list of the vehicle families the owner wants started.

### Q2. Board checks: E2 and E3 argument semantics, the frame budget, and the HH109 text

- **Options:** for E2/E3, (A) decide them from the OMSI reference (must be a description, not copied content); (B) record them as open. For the frame budget, (A) set a number; (B) keep it open.
- **Recommendation:** set a frame budget number (owner to give), and mark E2/E3 as open until a reference exists. The HH109 large text needs a screenshot.
- **Owner provides:** a frame-budget number; screenshots of NG272, HH109 and NF6D; a view on E2/E3.

**Index hand-off:** Q1 (document and defer) and Q2 (frame-budget number, screenshots).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: No per-vehicle key table; it goes to M-0141, triggered by the first vehicle that fails; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: The frame budget is 1 ms; E2 and E3 stay ❓; the HH109 text needs a screenshot; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Swarm b03 (2027-01-02)

2027-01-02 swarm b03: blocked, the visual acceptance, screenshots and golden images of the NG272, HH109 and NF6D boards need a game run. M-0141 and M-0100 items need a test, a screenshot record or a decision. Decision 0099 answers the key table and the frame budget; it leaves the HH109 large text to a screenshot, and the board checks and golden images cannot be made without the installation and the game.
