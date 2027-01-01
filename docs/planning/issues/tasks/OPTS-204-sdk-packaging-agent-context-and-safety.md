---
id: OPTS-204
type: task
title: "Research: SDK packaging, agent context and safety"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0201
epic: null
blocked_by: []
relates_to: [OPTS-206]
commits: [7800cf95]
labels: []
created: 2026-12-25
updated: 2027-01-01
---

# OPTS-204: Research: SDK packaging, agent context and safety

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Status** | done: report [204-sdk-packaging-and-safety.md](../../../dev/research/blender-toolkit/204-sdk-packaging-and-safety.md); combined in the OPTS-206 strategy. |
| **Area** | agent tooling, Blender, content authoring (no code yet) |
| **Kind** | research |

## Summary

Decide how the SDK is packaged for an agent: the documentation bundle, the tool API, prompt and context size, sandboxing of Blender runs, determinism, and the licensing of any shipped asset or library.

## Acceptance criteria

- A report defines the SDK contents and the size budget of its context.
- A safety model covers file access, network and subprocess use.
- Licensing of every bundled dependency is checked and named.

## Research (2026-12-25)

Report: [R-204](../../../dev/research/blender-toolkit/204-sdk-packaging-and-safety.md).

## Clean-room note

Findings about OMSI content come from the docs in `docs/src/formats/`, the reader code, and the project's own corpus notes only. No OMSI binary, string dump or asset is used (ADR-0002).

## Verification

- 2027-01-01: verified against master. Report R-204 (`docs/dev/research/blender-toolkit/204-sdk-packaging-and-safety.md`) added in commit 7800cf95. It defines the SDK contents with sizes and a context budget, a safety model for file access, network and subprocess use, and a licence table for every component named. Some licence entries are marked "from memory" or "not verified" in the report; none of those components is bundled by the proposed SDK.
