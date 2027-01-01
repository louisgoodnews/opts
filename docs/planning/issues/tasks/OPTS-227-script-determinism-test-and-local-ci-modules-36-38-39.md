---
id: OPTS-227
type: task
title: "Script determinism test and local CI modules 36, 38, 39"
status: blocked
resolution: null
priority: medium
severity: null
milestone: M-0202
epic: null
blocked_by: [OPTS-223, OPTS-226]
relates_to: []
commits: []
labels: []
created: 2026-12-25
updated: 2026-12-25
---

# OPTS-227: Script determinism test and local CI modules 36, 38, 39

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0202](../../../src/roadmap/phase-22/M-0202.md) |
| **Status** | blocked: no branch or commit yet; owner accepted the strategy 2026-12-25; depends on OPTS-223, OPTS-226. |
| **Area** | scripting language, runtime, editor |
| **Strategy item** | T8 in [219-strategy.md](../../../dev/research/opts-scripting/219-strategy.md), section 5 |

## Summary

Script determinism test and local CI modules 36, 38, 39. Decisions D1 to D8 of the strategy are accepted (2026-12-25).

## Depends on

- OPTS-223, OPTS-226

## Acceptance criteria

- Acceptance A4 passes in the full gate; `--list` shows the new modules.
- Follows `CLAUDE.md`: agent worktree, every cargo call under `flock /home/user/opts-build.lock`, no attribution in commits.

## Clean-room note

The language is OPTS's own. No OMSI script syntax or text is used (ADR-0002).

## Decision brief (2026-12-31)

No open question found.

The ticket is blocked by OPTS-223 and OPTS-226 (lines 11 and 35). Its acceptance items (A4 in the full gate, the new modules 36, 38 and 39 in `--list`) are implementation work. Nothing is needed from the owner now.
