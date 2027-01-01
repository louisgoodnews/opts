# 0077: The git pre-commit hook is not installed; its rule is removed from CLAUDE.md and CONTRIBUTING.md

| Field | Value |
| :--- | :--- |
| **Status** | accepted |
| **Date** | 2026-12-27 |
| **Decided by** | owner, relayed by the coordinator on 2026-12-27; recorded by the decision agent |
| **Scope** | OPTS-245; CLAUDE.md section 4; CONTRIBUTING.md (hook passage) |

## Context

`core.hooksPath` is unset in this clone, so `scripts/pre-commit` does not run on any commit. CLAUDE.md section 4 said commits must not bypass the hook, and CONTRIBUTING.md called it opt-in. `scripts/install-hooks.sh` would set `core.hooksPath` for every worktree of the repository, and the hook runs formatting, Clippy and Rustdoc (a build) on each commit.

## Options

- (a) Install the hook and keep the rule.
- (b) Remove the hook rule; keep the script files as an optional tool.
- (c) Install a shortened hook (format and conflict markers only).

## Decision

Option (b). The hook is not installed. The rule that commits must pass the hook is removed from CLAUDE.md section 4 and the opt-in passage is removed from CONTRIBUTING.md.

## Reason

The local gate (`scripts/local_ci.py`, decision 0074) is the merge check. It already covers what the hook would check before a merge. Installing the hook would add a build to every commit in every worktree.

## Consequences

- No commit in this clone runs the hook. The merge gate is the check.
- `scripts/install-hooks.sh`, `scripts/pre-commit` and `scripts/check_hook_evidence.py` stay in the repository. Nothing calls them as a rule.
- CLAUDE.md section 2 still says merges that fast-forward skip the commit hook. That sentence is outside this change; the owner did not ask to change it.
- OPTS-233 on the board cites "decision 0075" for its CLAUDE.md rewrite. 0075 is the allocator record, so OPTS-233 must cite its own number.

## Alternatives considered

- (a) and (c): not chosen, the build cost and the shared configuration remain.
