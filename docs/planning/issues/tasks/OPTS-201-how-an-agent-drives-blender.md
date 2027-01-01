---
id: OPTS-201
type: task
title: "Research: how an agent drives Blender"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0201
epic: null
blocked_by: []
relates_to: [OPTS-206]
commits: [ffda19f6]
labels: []
created: 2026-12-25
updated: 2027-01-01
---

# OPTS-201: Research: how an agent drives Blender

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Status** | done: report [201-blender-control-surfaces.md](../../../dev/research/blender-toolkit/201-blender-control-surfaces.md); combined in the OPTS-206 strategy. |
| **Area** | agent tooling, Blender, content authoring (no code yet) |
| **Kind** | research |

## Summary

Find the ways an agent can drive Blender: the `bpy` Python API run headless, an add-on that opens a socket, MCP servers for Blender, and the Blender CLI. Compare control, safety, reproducibility and what each costs to maintain.

## Acceptance criteria

- A report compares at least four control surfaces with a recommendation.
- Each surface states its safety model (who can run what).
- Headless operation on Linux and Windows is checked or marked unverified.

## Research (2026-12-25)

Report: [R-201](../../../dev/research/blender-toolkit/201-blender-control-surfaces.md).

## Clean-room note

Findings about OMSI content come from the docs in `docs/src/formats/`, the reader code, and the project's own corpus notes only. No OMSI binary, string dump or asset is used (ADR-0002).

## Verification

- 2027-01-01: verified against master. Report R-201 (`docs/dev/research/blender-toolkit/201-blender-control-surfaces.md`) added in commit ffda19f6. It compares four control surfaces (A to D) with a recommendation, states the safety model of each, and marks headless operation on Windows and macOS as unverified (no Blender run here).
