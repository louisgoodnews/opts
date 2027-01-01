# Git workflow

The steps from a new worktree to the merge, for agents and for people with write access. The binding rules are
[CLAUDE.md](CLAUDE.md) sections 1, 2 and 4; this page puts them in order. Outside contributors use a fork and a pull request
([CONTRIBUTING.md](CONTRIBUTING.md)).

## 1. What you may do

| Situation | Commit | Merge and push |
| :--- | :--- | :--- |
| You have an item and your own branch | yes | yes, by section 6 |
| Your task says "do not push" or "hand back" | yes | no: hand the branch back |
| Research | the report | the report, by section 6 |
| Review | no | no |

A restriction in the task text always wins over this table.

## 2. Create the worktree

```sh
git fetch origin
scripts/agent-worktree.sh <topic> origin/master
```

This creates `../opts-wt-<topic>` on the branch `agent/<topic>`. Without the second argument the branch starts at whatever the
main checkout has checked out, which can be old. Never edit or build in the main checkout.

## 3. Start the item

Mark the item in progress on your branch: the board line (`[~]`), the issue's status and the milestone
([planning.md](docs/rules/planning.md)).

## 4. Commit

Commit each complete step. Commit unfinished work too before you leave it: `git stash` is forbidden.

1. Read `git status` and `git diff --cached`. Stage only your files, by name.
2. If an issue changed, run `python3 scripts/planning/planning.py generate` and stage the result.
3. Write `<type>(<scope>): <imperative summary> (M-NNNN)`, at most 72 characters, and the reason in the body. No AI
   attribution.

## 5. Check

| When | Command |
| :--- | :--- |
| While working | `python scripts/local_ci.py --fast` |
| Before a commit that will be merged | `python scripts/local_ci.py --changed --tier commit` |
| Code change, before the merge | `python3 scripts/queue/queue.py add`, then commit the entry |
| Every 250 open entries | `python3 scripts/queue/queue.py batch` (the batch run, under the build lock) |

A code change is recorded, not compiled at the merge; the batch run is the compile gate (CLAUDE.md section 4,
[docs/queue/README.md](docs/queue/README.md)). If a check fails, fix the cause. The runner holds the build lock itself; for other builds see
[BUILDS.md](docs/agents/BUILDS.md).

## 6. Merge

1. Finish the bookkeeping: board, issue, milestone, `ROADMAP.md`, changelog.
2. Merge `origin/master` into your branch, solve the conflicts, commit.
3. If the commit changes code, record it with `python3 scripts/queue/queue.py add` and commit the entry. Run `--fast --strict` and read the summary.
4. Push the commit to `master`. If `master` moved, go back to step 2.
5. Remove the worktree, and touch the crate sources of the remaining ones.

Commands, conflict rules and details: [MERGE.md](docs/agents/MERGE.md).

## 7. Never

- Force-push, or rewrite commits that others can have fetched.
- Merge a commit that was not checked, or skip, disable or weaken a check.
- Run `git stash`, or check out a branch that another worktree holds.
- Remove a worktree that is dirty or not merged, or work in another agent's worktree.
- Commit secrets, OMSI assets, build output, or `docs/agents/FORUM.md`.

## 8. Hand back

Name the branch and its last commit, what changed, the checks with their exit codes, every skipped module, and what is
still open.
