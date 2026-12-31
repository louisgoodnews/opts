---
id: ISS-210
type: story
title: "Committed fixtures `assets/test/bench/` and `expected.json`"
status: blocked
resolution: null
priority: low
severity: null
milestone: M-0201
epic: ISS-200
blocked_by: [ISS-208]
relates_to: []
commits: []
labels: []
created: 2026-12-25
updated: 2026-12-31
---

# ISS-210: Committed fixtures `assets/test/bench/` and `expected.json`

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Epic** | [ISS-200](../epics/ISS-200-blender-agent-toolkit-epic.md) |
| **Status** | blocked (2026-12-27, branch `agent/blender-chain`): the fixtures must come from the kit's glTF export, which is ISS-208 step 2 and is not on master; no Blender binary is on PATH. Chain stopped here; see [hand-back](../../../dev/research/blender-chain-handback.md). |
| **Area** | agent tooling, Blender, content authoring |
| **Strategy item** | S4 in [206-strategy.md](../../../dev/research/blender-toolkit/206-strategy.md), section 6 |

## Summary

Committed fixtures `assets/test/bench/` and `expected.json`. This is one step of the first vertical slice (one static bench) in the strategy report. It does not start until its dependency is decided or done.

## Depends on

- ISS-208, ISS-209 and D5 (platform gate)

## Acceptance criteria

- AT3 and AT8 pass; `expected.json` changes only in the same commit as its fixture.
- The module or tool follows the rules in `CLAUDE.md` (agent worktree, one build at a time, no attribution in commits or PRs).

## Clean-room note

Blender and its add-ons are GPL: the SDK calls a user-installed binary and never bundles it (research [204](../../../dev/research/blender-toolkit/204-sdk-packaging-and-safety.md)). No OMSI binary or asset is used (ADR-0002).
