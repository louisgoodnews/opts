---
id: OPTS-203
type: task
title: "Research: export and validation pipeline"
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

# OPTS-203: Research: export and validation pipeline

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Status** | in progress: report [203-export-and-validation.md](../../../dev/research/blender-toolkit/203-export-and-validation.md); combined in the OPTS-206 strategy. |
| **Area** | agent tooling, Blender, content authoring (no code yet) |
| **Kind** | research |

## Summary

Find how a Blender scene becomes an OPTS asset: export paths (`.o3d` writer or an intermediate such as glTF), round-trip checks with the readers, and the validators that run in the local CI.

## Acceptance criteria

- A report compares at least three export paths.
- Each path names how a result is validated before it is accepted.
- A validation plan that runs under `scripts/local_ci.py` on Linux, macOS and Windows is proposed.

## Research (2026-12-25)

Report: [R-203](../../../dev/research/blender-toolkit/203-export-and-validation.md).

## Clean-room note

Findings about OMSI content come from the docs in `docs/src/formats/`, the reader code, and the project's own corpus notes only. No OMSI binary, string dump or asset is used (ADR-0002).

## Verification

- 2027-01-01: NOT verified. Report R-203 (`docs/dev/research/blender-toolkit/203-export-and-validation.md`, commit 255e72ea) compares five export paths and proposes a validation plan for Linux, macOS and Windows. But the criterion "Each path names how a result is validated before it is accepted" is not met: the export-paths table has no validation column, and paths B (OBJ) and C (FBX) name no validator (only path A and D are covered in the Validation section). Missing: a validation statement for paths B and C in R-203, then set done again.
