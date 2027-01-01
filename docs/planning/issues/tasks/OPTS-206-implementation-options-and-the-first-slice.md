---
id: OPTS-206
type: task
title: "Strategy: implementation options and the first slice"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0201
epic: null
blocked_by: []
relates_to: []
commits: [f686b275]
labels: []
created: 2026-12-25
updated: 2026-12-25
---

# OPTS-206: Strategy: implementation options and the first slice

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Status** | done: strategy `f686b275` in [206-strategy.md](../../../dev/research/blender-toolkit/206-strategy.md); owner decisions D1 to D7 answered 2026-12-25. |
| **Area** | agent tooling, Blender, content authoring (no code yet) |
| **Kind** | research |

## Summary

Read R-201 to R-205 and propose one strategy: architecture, the first vertical slice (one object type, end to end), the decisions the owner must make, and the implementation issues that follow.

## Acceptance criteria

- A strategy report names the architecture and the first slice with its acceptance tests.
- Owner decisions are listed, each with a recommendation.
- Implementation issues for the first slice are listed in the report and created in the tracker.

## Research (2026-12-25)

Report: [R-206](../../../dev/research/blender-toolkit/206-strategy.md).

## Clean-room note

Findings about OMSI content come from the docs in `docs/src/formats/`, the reader code, and the project's own corpus notes only. No OMSI binary, string dump or asset is used (ADR-0002).
