---
id: OPTS-220
type: task
title: "Language-service crate `opts-script-lang` (L2): lexer, parser, diagnostics"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0202
epic: null
blocked_by: []
relates_to: []
commits: [f14ab98b]
labels: []
created: 2026-12-25
updated: 2026-12-25
---

# OPTS-220: Language-service crate `opts-script-lang` (L2): lexer, parser, diagnostics

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0202](../../../src/roadmap/phase-22/M-0202.md) |
| **Status** | done: f14ab98b |
| **Area** | scripting language, runtime, editor |
| **Strategy item** | T1 in [219-strategy.md](../../../dev/research/opts-scripting/219-strategy.md), section 5 |

## Summary

Language-service crate `opts-script-lang` (L2): lexer, parser, diagnostics. Decisions D1 to D8 of the strategy are accepted (2026-12-25).

## Depends on

- none

## Acceptance criteria

- Fixtures parse each slice construct and reject each malformed fixture at the right line and column.
- Follows `CLAUDE.md`: agent worktree, every cargo call under `flock /home/user/opts-build.lock`, no attribution in commits.

## Clean-room note

The language is OPTS's own. No OMSI script syntax or text is used (ADR-0002).
