# 0037: Worktree cleanup removes only merged and clean worktrees and their branch references

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-02 |
| **Decided by** | coordinator, on the OPTS-024 research |
| **Scope** | OPTS-024; the registered worktrees and the branch references under `agent/` |

## Context
`agent/residual`, `agent/bellow` and `agent/doors` are already on master (their work is merged), so their references hold nothing unique. Untracked files that were in the bellow and doors trees cannot be recovered from git. Several merged worktrees are clean; others hold uncommitted files, which git does not keep.

## Options
a. Delete every worktree and branch. Rejected: loses dirty work and unmerged branches.
b. Delete only worktrees that are clean and whose branch is an ancestor of master; delete their branch references. Chosen.
c. Keep everything until owners decide. Rejected: leaves stale references that no one needs.

## Decision
Option b. Kept: every unmerged branch (`agent/iss033-test-support`, `agent/roadmap-036` and any other with commits not on master), and every merged worktree with uncommitted files (the decisions on those trees go to the coordinator as their own items). The OPTS-024 untracked files are recorded as not recoverable.

## Consequences
Branch references for merged work are gone; their commits stay in master.
