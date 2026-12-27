# 0009: Merges go straight to master from now on

| Field | Value |
| :--- | :--- |
| **Status** | superseded by [0074](0074-worktree-merge-flow.md) (2026-12-27); the merge target is still `master` |
| **Date** | 2026-12-01 |
| **Decided by** | owner |
| **Scope** | merge flow; `CLAUDE.md` section 2 and the board's fast-forward note still describe integration first |

## Context
Merges went agent branch, then integration, then master. Integration duplicated the merges and caused repeated conflicts in the board and roadmap files.

## Decision
Agent branches merge into master; integration is left where it is (it is an ancestor of master). The owner asked that master be the working branch.

## Consequences
`CLAUDE.md` and BOARD.md describe the old flow and need an update; until that is done, this record is the rule.

## Notes
- docs updated 2026-12-01 in commit d8340047 (`CLAUDE.md` section 2, BOARD changelog).
