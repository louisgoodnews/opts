---
id: ISS-264
type: epic
title: "Epic: vehicles and complex objects from pictures"
status: backlog
resolution: null
priority: low
severity: null
milestone: M-0210
epic: null
blocked_by: []
relates_to: [ISS-270, ISS-271, ISS-272]
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# ISS-264: Epic: vehicles and complex objects from pictures

## Description

An AI agent rebuilds a real vehicle for OPTS from pictures and published facts, so that people who do not want to model everything in Blender by hand can create content too. The agent does not draw a free mesh. It assembles the vehicle from a **modular system** of adjustable parts and corrects it until it matches the pictures.

This epic holds the whole plan of [M-0210](../../../src/roadmap/phase-21/M-0210.md). It builds on the [Blender agent toolkit](ISS-200-blender-agent-toolkit-epic.md). Nothing is implemented yet; the owner asked on 2026-12-31 to plan it first.

Children: ISS-265 to ISS-269 (epics), ISS-270 to ISS-272 (research and strategy).

## Done when

- [ ] The strategy (ISS-272) is accepted.
- [ ] The five epics have implementation issues or are dropped with a reason.
- [ ] One bus that OPTS made itself, rebuilt by an agent, drives in the game.

## Decision brief (2026-12-31)

**Question 1: Is the strategy (ISS-272) accepted, and when?** Done-when item 1 waits for it. ISS-272 is `backlog` and blocked by ISS-270 (findings) and ISS-271 (rights on pictures), both `backlog` (`docs/planning/issues/tasks/ISS-270-*.md`, `ISS-271-*.md`).
- A. Accept the strategy after ISS-270 and ISS-271 are written. Benefit: one plan before any build. Cost: the owner reads the research. Risk: low.
- B. Accept only the first slice (one simple solo bus, outside, three pictures, no interior, no scripts; ISS-272 Description). Benefit: smaller decision. Cost: later slices need a second decision. Risk: scope drift.
- C. Drop the epic now. Benefit: no cost. Cost: the 2026-12-31 plan is lost. Risk: low, since nothing is built.

*Recommendation: A, after ISS-271.* The rights report decides whether pictures may be used at all (ADR-0002 forbids OMSI models as reference). *If deferred:* the epic stays in backlog; children ISS-265 to ISS-269 cannot start; nothing breaks.

**Question 2: Is the priority right?** All children are `low` in the frontmatter (`ISS-264`, `ISS-265` to `ISS-269`). *Recommendation:* keep `low` until Question 1 is answered. *If deferred:* no effect.

**Evidence read:** `ISS-264` Description and Done-when; `ISS-272` frontmatter and Description; `ISS-271` frontmatter and Description.

**Owner needs:** one answer to Question 1 (A, B or C); confirm or change the priority.
