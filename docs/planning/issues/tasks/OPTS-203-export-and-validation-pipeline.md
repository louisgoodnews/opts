---
id: OPTS-203
type: task
title: "Research: export and validation pipeline"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0201
epic: null
blocked_by: []
relates_to: [OPTS-206]
commits: [8ed65508]
labels: []
created: 2026-12-25
updated: 2027-01-02
---

# OPTS-203: Research: export and validation pipeline

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Status** | done: report [203-export-and-validation.md](../../../dev/research/blender-toolkit/203-export-and-validation.md) names a validation for each of the five export paths; path C (FBX) stays unvalidated as open item OI-1; combined in the OPTS-206 strategy. |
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

- 2027-01-01: the report R-203 (`docs/dev/research/blender-toolkit/203-export-and-validation.md`, commit 255e72ea) compares five export paths and proposes a validation plan for Linux, macOS and Windows. Its section "Validation per export path" now has a `Validation:` statement for each path A to E. Path A names the existing glTF checker (V1 to V3, module `28-assets`). Path B names a proposed OBJ rule set (P-B, not yet built; open item OI-2). Path C names no validator: no free FBX checker exists, so it stays unvalidated (open item OI-1). Path D names round trip R3, and path E is not applicable. Acceptance criteria 1 and 3 are met. Criterion 2 is met because the remaining gap (OI-1) is recorded as an open item in the report. Status set to done in commit 8ed65508.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **OI-1.** Open on 2027-01-02, not decided. Recommendation: Drop path C, or read the licence of the checker first. Until then path C stays unvalidated and its results are not accepted; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **OI-2.** Decision 2027-01-02: Confirm O1 to O5 with the two negative fixtures; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
  Follow-up: a new ticket is needed.
