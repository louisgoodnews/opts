---
id: ISS-203
type: task
title: "Research: export and validation pipeline"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0201
epic: null
blocked_by: []
relates_to: [ISS-206]
commits: []
labels: []
created: 2026-12-25
updated: 2026-12-25
---

# ISS-203: Research: export and validation pipeline

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Status** | done: report [203-export-and-validation.md](../../../dev/research/blender-toolkit/203-export-and-validation.md); combined in the ISS-206 strategy. |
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
