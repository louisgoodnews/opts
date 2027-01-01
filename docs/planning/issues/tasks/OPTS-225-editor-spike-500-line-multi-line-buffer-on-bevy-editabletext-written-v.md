---
id: OPTS-225
type: task
title: "Editor spike: 500-line multi-line buffer on Bevy EditableText; written verdict keep Option A or switch to C"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0202
epic: null
blocked_by: []
relates_to: []
commits: [4b658d1c]
labels: []
created: 2026-12-25
updated: 2026-12-25
---

# OPTS-225: Editor spike: 500-line multi-line buffer on Bevy EditableText; written verdict keep Option A or switch to C

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0202](../../../src/roadmap/phase-22/M-0202.md) |
| **Status** | done: 4b658d1c (2026-12-25): verdict keep Option A; 4 capabilities pass, undo fails (not built into the widget); desktop checklist open |
| **Area** | scripting language, runtime, editor |
| **Strategy item** | T6 in [219-strategy.md](../../../dev/research/opts-scripting/219-strategy.md), section 5 |

## Summary

Editor spike: 500-line multi-line buffer on Bevy EditableText; written verdict keep Option A or switch to C. Decisions D1 to D8 of the strategy are accepted (2026-12-25).

## Depends on

- none

## Acceptance criteria

- Spike report gives pass or fail for each capability, plus a desktop checklist.
- Follows `CLAUDE.md`: agent worktree, every cargo call under `flock /home/user/opts-build.lock`, no attribution in commits.

## Clean-room note

The language is OPTS's own. No OMSI script syntax or text is used (ADR-0002).
