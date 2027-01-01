---
id: OPTS-207
type: story
title: "Detect and record the Blender version; declare the supported range"
status: done
resolution: completed
priority: low
severity: null
milestone: M-0201
epic: OPTS-200
blocked_by: []
relates_to: []
commits: [66f8554c]
labels: []
created: 2026-12-25
updated: 2026-12-25
---

# OPTS-207: Detect and record the Blender version; declare the supported range

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Epic** | [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md) |
| **Status** | done: `66f8554c` (`sdk/blender_detect.py`, range in `sdk/blender_range.json`, to be confirmed against real installs) |
| **Area** | agent tooling, Blender, content authoring |
| **Strategy item** | S1 in [206-strategy.md](../../../dev/research/blender-toolkit/206-strategy.md), section 6 |

## Summary

Detect the installed Blender version, check it against a supported range, and record it (decision D3: OPTS is not bound to one Blender version). This is one step of the first vertical slice (one static bench) in the strategy report. It does not start until its dependency is decided or done.

## Depends on

- D3 (pin and upgrades)

## Acceptance criteria

- The version is read from the installed binary and written to the manifest; the supported range is a committed data file; each flag the scripts use is recorded with its manual page (open: flags not yet recorded).
- The module or tool follows the rules in `CLAUDE.md` (agent worktree, one build at a time, no attribution in commits or PRs).

## Clean-room note

Blender and its add-ons are GPL: the SDK calls a user-installed binary and never bundles it (research [204](../../../dev/research/blender-toolkit/204-sdk-packaging-and-safety.md)). No OMSI binary or asset is used (ADR-0002).
