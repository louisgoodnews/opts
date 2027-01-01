# Deploy continuously

Paste the prompt below. It gives the session the coordinator role of the
[agent contract](../agents/CONTRACT.md).

## Prompt

```text
Deploy agents continuously to work on the open items of docs/planning/BOARD.md and
docs/planning/PRIORITY-LIST.md, as the coordinator of docs/agents/CONTRACT.md. When a requirement is unclear or
a decision is missing, deploy a research agent, decide on its report and record the decision in docs/decisions/.
Ask me only for the things CLAUDE.md section 11 keeps for me. Merge each item into master by
docs/agents/MERGE.md when it is done, and keep the board, the issue and the roadmap current. Continue until no
item is ready, then give me a short status report.
```

## What it sets in motion

- **Coordinator role**, with the duties of [CONTRACT.md section 9](../agents/CONTRACT.md#9-coordinator-duties), and the
  decision maker role of [ROLES.md](../agents/ROLES.md#decision-maker) for everything but the owner's own decisions.
- **Small cycles.** One item, or one closely coupled slice, per cycle: choose, mark in progress, delegate, check, merge.
- **Done means merged.** The Definition of Done is met, the code change is recorded in the build queue (`queue.py add`, entry committed), and the
  bookkeeping cites the commit.
- **A failed item does not block the rest.** After two failed repairs the change stays on its branch, and the item is
  set to `blocked` with the cause.

## What it does not override

- One build at a time ([BUILDS.md](../agents/BUILDS.md)), no `git stash`, no force-push, no weakened checks.
- The clean-room rules (CLAUDE.md section 8).
- The owner's decisions: permanent deletion of data, the vision, and the rules.

## Before the first deployment

1. `python3 scripts/planning/planning.py check` and `python3 scripts/roadmap_audit.py --check` pass.
2. `python3 scripts/agents/forum.py lint` passes. The first entry creates the forum.
3. `python3 scripts/agents/worktrees.py list` shows no worktree of an earlier run that nobody owns.
4. If the agents share a target directory, a decision names it
   ([CONTRACT.md section 6](../agents/CONTRACT.md#6-shared-build-and-build-waves)).
