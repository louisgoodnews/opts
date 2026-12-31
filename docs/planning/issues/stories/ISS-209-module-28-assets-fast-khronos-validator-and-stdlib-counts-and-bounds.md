---
id: ISS-209
type: story
title: "Module `28-assets` (fast): Khronos validator and stdlib counts and bounds"
status: in-progress
resolution: null
priority: low
severity: null
milestone: M-0201
epic: ISS-200
blocked_by: []
relates_to: [ISS-210]
commits: [347017da]
labels: []
created: 2026-12-25
updated: 2026-12-26
---

# ISS-209: Module `28-assets` (fast): Khronos validator and stdlib counts and bounds

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Epic** | [ISS-200](../epics/ISS-200-blender-agent-toolkit-epic.md) |
| **Status** | in progress: module `28-assets`, counts and bounds (V2, V3), negatives and skip rules are on branch `agent/iss209-assets-validator` (`347017da`); open: needs the npm package `gltf-validator` (network download, not pinned yet) for AT2 and the validator half of AT4, and the fixtures of ISS-210. The Node.js floor 18 is a first guess. |
| **Area** | agent tooling, Blender, content authoring |
| **Strategy item** | S3 in [206-strategy.md](../../../dev/research/blender-toolkit/206-strategy.md), section 6 |

## Summary

Module `28-assets` (fast): Khronos validator and stdlib counts and bounds. This is one step of the first vertical slice (one static bench) in the strategy report. It does not start until its dependency is decided or done.

## Depends on

- D4 (Node.js in local CI)

## Acceptance criteria

- AT2, AT4, AT6 and AT7 from the strategy pass.
- The module or tool follows the rules in `CLAUDE.md` (agent worktree, one build at a time, no attribution in commits or PRs).

## Clean-room note

Blender and its add-ons are GPL: the SDK calls a user-installed binary and never bundles it (research [204](../../../dev/research/blender-toolkit/204-sdk-packaging-and-safety.md)). No OMSI binary or asset is used (ADR-0002).
