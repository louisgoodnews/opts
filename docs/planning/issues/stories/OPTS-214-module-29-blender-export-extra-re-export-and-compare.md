---
id: OPTS-214
type: story
title: "Module `29-blender-export` (extra): re-export and compare"
status: backlog
resolution: null
priority: low
severity: null
milestone: M-0201
epic: OPTS-200
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-25
updated: 2026-12-25
---

# OPTS-214: Module `29-blender-export` (extra): re-export and compare

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Epic** | [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md) |
| **Status** | open: no branch or commit yet; owner decisions D1 to D7 answered 2026-12-25 (strategy section 9); start in order. |
| **Area** | agent tooling, Blender, content authoring |
| **Strategy item** | S8 in [206-strategy.md](../../../dev/research/blender-toolkit/206-strategy.md), section 6 |

## Summary

Module `29-blender-export` (extra): re-export and compare. This is one step of the first vertical slice (one static bench) in the strategy report. It does not start until its dependency is decided or done.

## Depends on

- OPTS-208, OPTS-210

## Acceptance criteria

- Passes on the pinned Blender; without it, the module skips and names the missing binary.
- The module or tool follows the rules in `CLAUDE.md` (agent worktree, one build at a time, no attribution in commits or PRs).

## Clean-room note

Blender and its add-ons are GPL: the SDK calls a user-installed binary and never bundles it (research [204](../../../dev/research/blender-toolkit/204-sdk-packaging-and-safety.md)). No OMSI binary or asset is used (ADR-0002).

## Decision brief (2026-12-31)

No open question found. The ticket states no decision that is missing. Its gate is dependency order, not an owner choice.

- Dependencies: OPTS-208 and OPTS-210 both exist as tickets (`docs/planning/issues/tasks/OPTS-208-*.md`, `OPTS-210-*.md`). Their status was not read in this brief (unverified).
- The owner decisions D1 to D7 were answered on 2026-12-25 (`docs/dev/research/blender-toolkit/206-strategy.md:202`, section 9). The ticket's status line cites this.

Owner needs: nothing for this ticket. When OPTS-208 and OPTS-210 close, this ticket can start. Deferral has no cost beyond waiting, since the ticket is low priority and in backlog.
