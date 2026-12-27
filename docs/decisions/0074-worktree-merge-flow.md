# 0074: Agents merge their worktree branches locally after the full gate; no pull requests

- **Status:** accepted
- **Date:** 2026-12-27
- **Decided by:** the project owner, who asked for a fast process and no owner sign-off for routine steps
- **Scope:** `CLAUDE.md` sections 2 and 11; `scripts/prflow/README.md` (the pull request flow is no longer the merge path); `CONTRIBUTING.md` hand-back wording
- **Supersedes:** [0009](0009-merge-flow-master.md) (merges go straight to master, but through pull requests)

## Context
Pull requests added a draft and ready step. GitHub did not always apply the ready state the tool reported, and several merges stalled while the local gate had already passed. Owner approval was also needed for routine steps, which slowed the work down.

## Decision
- An agent works in its worktree on `agent/<topic>`, merges `origin/master` into it, runs the full local gate (`scripts/local_ci.py --all --os all --strict`) on that exact commit, and merges the gated commit into `master`.
- `master` is pushed to origin after the merge.
- No pull request and no GitHub checks take part in the merge decision.
- Unclear work goes to a research agent, whose report lives in `docs/dev/research/`. Questions and new problems become a new ticket in `docs/dev/issues/`.

## Consequences
- The merge gate stays the same. Only the transport changes: the gated commit must still be the merged commit, and every skipped module must be named.
- `scripts/pr-lifecycle.py` stays in the repository until its documentation is updated; the merge path does not use it.
- Owner sign-off is needed only for permanent data deletion, changes to the vision, and changes to these rules.

## Alternatives considered
- Keep pull requests and fix the ready step. Rejected: it costs time on every merge, and the owner still had to click on GitHub.
- Keep owner sign-off per merge. Rejected: the owner asked not to be asked for routine merges.
