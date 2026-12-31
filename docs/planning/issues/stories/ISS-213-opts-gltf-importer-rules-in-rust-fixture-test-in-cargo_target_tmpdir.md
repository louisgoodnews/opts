---
id: ISS-213
type: story
title: "OPTS glTF importer rules in Rust (fixture test in `CARGO_TARGET_TMPDIR`)"
status: backlog
resolution: null
priority: low
severity: null
milestone: M-0201
epic: ISS-200
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-25
updated: 2026-12-25
---

# ISS-213: OPTS glTF importer rules in Rust (fixture test in `CARGO_TARGET_TMPDIR`)

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Epic** | [ISS-200](../epics/ISS-200-blender-agent-toolkit-epic.md) |
| **Status** | open: no branch or commit yet; owner decisions D1 to D7 answered 2026-12-25 (strategy section 9); start in order. |
| **Area** | agent tooling, Blender, content authoring |
| **Strategy item** | S7 in [206-strategy.md](../../../dev/research/blender-toolkit/206-strategy.md), section 6 |

## Summary

OPTS glTF importer rules in Rust (fixture test in `CARGO_TARGET_TMPDIR`). This is one step of the first vertical slice (one static bench) in the strategy report. It does not start until its dependency is decided or done.

## Depends on

- ISS-210 and D1; may move to a second slice

## Acceptance criteria

- The importer accepts the good fixture and rejects the scale-fault fixture with a named rule.
- The module or tool follows the rules in `CLAUDE.md` (agent worktree, one build at a time, no attribution in commits or PRs).

## Clean-room note

Blender and its add-ons are GPL: the SDK calls a user-installed binary and never bundles it (research [204](../../../dev/research/blender-toolkit/204-sdk-packaging-and-safety.md)). No OMSI binary or asset is used (ADR-0002).
