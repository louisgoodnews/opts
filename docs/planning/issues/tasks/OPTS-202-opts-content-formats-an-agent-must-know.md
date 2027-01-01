---
id: OPTS-202
type: task
title: "Research: OPTS content formats an agent must know"
status: in-progress
resolution: null
priority: medium
severity: null
milestone: M-0201
epic: null
blocked_by: []
relates_to: [OPTS-206]
commits: []
labels: []
created: 2026-12-25
updated: 2027-01-01
---

# OPTS-202: Research: OPTS content formats an agent must know

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Status** | in progress: report [202-opts-content-formats.md](../../../dev/research/blender-toolkit/202-opts-content-formats.md); combined in the OPTS-206 strategy. |
| **Area** | agent tooling, Blender, content authoring (no code yet) |
| **Kind** | research |

## Summary

Decide what an agent must know about each content type (scenery objects, vehicles, interiors, the `.o3d` and `.sco` formats) to produce valid content, and what the SDK must say about each. Use the docs in `docs/src/formats/` and the reader code only.

## Acceptance criteria

- A report lists per content type the facts an agent needs, with a pointer to the doc or code.
- Gaps in the docs are named as issues, not guessed.
- Clean-room constraints are stated for each format.

## Research (2026-12-25)

Report: [R-202](../../../dev/research/blender-toolkit/202-opts-content-formats.md).

## Clean-room note

Findings about OMSI content come from the docs in `docs/src/formats/`, the reader code, and the project's own corpus notes only. No OMSI binary, string dump or asset is used (ADR-0002).

## Verification

- 2027-01-01: NOT verified. Report R-202 (`docs/dev/research/blender-toolkit/202-opts-content-formats.md`, commit 1de18cbb) gives facts per content type, clean-room constraints per format, and 16 gaps (section 2). But the acceptance criterion "Gaps in the docs are named as issues" is not met: the report says the gaps "could become an issue", and no ticket exists for them in `docs/planning/issues/` (grep for the gap topics finds none). Missing: file one issue per gap (or a ticket that lists them), then set done again.
