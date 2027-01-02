---
id: OPTS-264
type: epic
title: "Epic: vehicles and complex objects from pictures"
status: backlog
resolution: null
priority: low
severity: null
milestone: M-0210
epic: null
blocked_by: []
relates_to: [OPTS-270, OPTS-271, OPTS-272]
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-264: Epic: vehicles and complex objects from pictures

## Description

An AI agent rebuilds a real vehicle for OPTS from pictures and published facts, so that people who do not want to model everything in Blender by hand can create content too. The agent does not draw a free mesh. It assembles the vehicle from a **modular system** of adjustable parts and corrects it until it matches the pictures.

This epic holds the whole plan of [M-0210](../../../src/roadmap/phase-21/M-0210.md). It builds on the [Blender agent toolkit](OPTS-200-blender-agent-toolkit-epic.md). Nothing is implemented yet; the owner asked on 2026-12-31 to plan it first.

Children: OPTS-265 to OPTS-269 (epics), OPTS-270 to OPTS-272 (research and strategy).

## Done when

- [ ] The strategy (OPTS-272) is accepted.
- [ ] The five epics have implementation issues or are dropped with a reason.
- [ ] One bus that OPTS made itself, rebuilt by an agent, drives in the game.

## Decision brief (2026-12-31)

**Question 1: Is the strategy (OPTS-272) accepted, and when?** Done-when item 1 waits for it. OPTS-272 is `backlog` and blocked by OPTS-270 (findings) and OPTS-271 (rights on pictures), both `backlog` (`docs/planning/issues/tasks/OPTS-270-*.md`, `OPTS-271-*.md`).
- A. Accept the strategy after OPTS-270 and OPTS-271 are written. Benefit: one plan before any build. Cost: the owner reads the research. Risk: low.
- B. Accept only the first slice (one simple solo bus, outside, three pictures, no interior, no scripts; OPTS-272 Description). Benefit: smaller decision. Cost: later slices need a second decision. Risk: scope drift.
- C. Drop the epic now. Benefit: no cost. Cost: the 2026-12-31 plan is lost. Risk: low, since nothing is built.

*Recommendation: A, after OPTS-271.* The rights report decides whether pictures may be used at all (ADR-0002 forbids OMSI models as reference). *If deferred:* the epic stays in backlog; children OPTS-265 to OPTS-269 cannot start; nothing breaks.

**Question 2: Is the priority right?** All children are `low` in the frontmatter (`OPTS-264`, `OPTS-265` to `OPTS-269`). *Recommendation:* keep `low` until Question 1 is answered. *If deferred:* no effect.

**Evidence read:** `OPTS-264` Description and Done-when; `OPTS-272` frontmatter and Description; `OPTS-271` frontmatter and Description.

**Owner needs:** one answer to Question 1 (A, B or C); confirm or change the priority.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The strategy is accepted only after OPTS-270 and OPTS-271 are written; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q2.** Decision 2027-01-02: Priority stays low; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
