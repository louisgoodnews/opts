# Git rules

The step-by-step procedure is [WORKFLOW.md](../../WORKFLOW.md). The rules are CLAUDE.md sections 1, 2 and 7 and
[decision 0074](../decisions/0074-worktree-merge-flow.md).

## Branches and worktrees

- The main branch is `master`. `integration` is not a merge target.
- An agent works in its own worktree `../opts-wt-<topic>` on `agent/<topic>`, created by
  `scripts/agent-worktree.sh <topic> origin/master`. It MUST NOT edit or build in the main checkout, or check out
  a branch that another worktree holds.
- `git stash` MUST NOT be used: the stash list is shared by all worktrees. Commit work in progress instead.

## Commits

- The message format is `<type>(<scope>): <imperative summary> (M-NNNN)`, at most 72 characters, with the reason in
  the body (standards 1.10, Definition of Done 8).
- A commit MUST NOT carry AI attribution or model names (CLAUDE.md section 7).
- Commit only files your session changed. Read `git status` and `git diff --cached` first.
- Moves and content changes SHOULD be separate commits, so that git tracks the renames.
- Secrets MUST NOT be committed. *(script)*

## Merging

- An agent merges its own branch into `master` and pushes it, without a pull request. A code change is recorded in the build queue first (its entry is committed); the batch run is the compile gate
  on that exact commit. The rules are in [MERGE.md](../agents/MERGE.md).
- Commits are not squashed. A history that others can have fetched MUST NOT be rewritten, and `master` is never
  force-pushed.
- Outside contributors use a fork and a pull request ([CONTRIBUTING.md](../../CONTRIBUTING.md)).
