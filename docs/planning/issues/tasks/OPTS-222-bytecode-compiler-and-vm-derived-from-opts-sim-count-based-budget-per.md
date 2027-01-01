---
id: OPTS-222
type: task
title: "Bytecode compiler and VM derived from `opts-sim`, count-based budget, per-handler fault isolation"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0202
epic: null
blocked_by: []
relates_to: [OPTS-246]
commits: [3537f12e, e75d2932]
labels: []
created: 2026-12-25
updated: 2026-12-27
---

# OPTS-222: Bytecode compiler and VM derived from `opts-sim`, count-based budget, per-handler fault isolation

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0202](../../../src/roadmap/phase-22/M-0202.md) |
| **Status** | done 2026-12-27 for the object slice: VM in `opts-script-lang` (`3537f12e`, decision 0076 fix `e75d2932`, branch `agent/iss222`); A2 and A3 pass; vehicle and person host surface open (OPTS-246). Hand-back: [iss222-handback.md](../../../dev/research/iss222-handback.md). |
| **Area** | scripting language, runtime, editor |
| **Strategy item** | T3 in [219-strategy.md](../../../dev/research/opts-scripting/219-strategy.md), section 5 |

## Summary

Bytecode compiler and VM derived from `opts-sim`, count-based budget, per-handler fault isolation. Decisions D1 to D8 of the strategy are accepted (2026-12-25).

## Depends on

- OPTS-221

## Acceptance criteria

- Acceptance A2 and A3 pass.
- Follows `CLAUDE.md`: agent worktree, every cargo call under `flock /home/user/opts-build.lock`, no attribution in commits.

## Clean-room note

The language is OPTS's own. No OMSI script syntax or text is used (ADR-0002).
