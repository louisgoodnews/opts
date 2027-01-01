---
id: OPTS-205
type: task
title: "Research: novel approaches"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0201
epic: null
blocked_by: []
relates_to: [OPTS-206]
commits: [74b18cda]
labels: []
created: 2026-12-25
updated: 2027-01-01
---

# OPTS-205: Research: novel approaches

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Status** | done: report [205-novel-approaches.md](../../../dev/research/blender-toolkit/205-novel-approaches.md); combined in the OPTS-206 strategy. |
| **Area** | agent tooling, Blender, content authoring (no code yet) |
| **Kind** | research |

## Summary

Survey new ways to build OPTS content with agents: procedural and parametric kits, measured-dimension templates from the corpus, image or text to 3D with human review, agent-in-the-loop checks, and checks against the game engine.

## Acceptance criteria

- A report proposes at least five approaches, each with its risk and its cheapest test.
- Each approach states which clean-room constraint it touches.
- Approaches are ranked by value against effort, with the ranking reasoned.

## Research (2026-12-25)

Report: [R-205](../../../dev/research/blender-toolkit/205-novel-approaches.md).

## Clean-room note

Findings about OMSI content come from the docs in `docs/src/formats/`, the reader code, and the project's own corpus notes only. No OMSI binary, string dump or asset is used (ADR-0002).

## Verification

- 2027-01-01: verified against master. Report R-205 (`docs/dev/research/blender-toolkit/205-novel-approaches.md`) added in commit 74b18cda. It proposes eight approaches (A1 to A8), each with risk, clean-room constraint and cheapest test, and ranks them by value against effort with reasons.
