# Merging into master

Agents merge their own branches, without pull requests and without GitHub checks. A code change is recorded in the build queue ([docs/queue/README.md](../queue/README.md)); the batch run on `master` is the compile gate.
The rules are CLAUDE.md sections 2 and 4, from the decisions [0074](../decisions/0074-worktree-merge-flow.md) and
[0089](../decisions/0089-gate-change-based-selection.md). A task text can keep the merge for the coordinator; then
the agent stops after step 3 and hands the branch back.

## Procedure

```sh
git status                                           # 1. everything is committed
git fetch origin && git merge origin/master          # 2. bring master in, solve conflicts, commit
python3 scripts/queue/queue.py add                   # 3. code change: record it, then commit the entry
git push origin HEAD:master                          # 4. fast-forward master to the recorded commit
```

5. Post `DONE`, if you are deployed. Remove the worktree ([CONTRACT.md section 5](CONTRACT.md#5-worktrees)).

## Rules

- The merged commit is the checked commit. If `master` moved after step 3, git rejects the push: start again at
  step 2. Never force the push.
- Exit code 0 is needed. Read the summary, and name every `SKIP` line and every module that did not run in the
  hand-back.
- A branch is merged with its bookkeeping: board, issue, milestone, roadmap and changelog
  ([planning.md](../rules/planning.md)).
- Commits are not squashed or rewritten.
- Nobody merges a report. Before you merge another agent's branch, run the check in its worktree and read the exit
  code yourself (CLAUDE.md section 5).
- `scripts/pr-lifecycle.py` is not part of this path. Outside contributors send a pull request
  ([CONTRIBUTING.md](../../CONTRIBUTING.md)).

## Conflicts

| File | How |
| :--- | :--- |
| `docs/planning/ISSUES.md`, `docs/planning/PRIORITY-LIST.md` | `python3 scripts/planning/planning.py generate` |
| `docs/src/roadmap/README.md`, checklists of the phase pages | solve `ROADMAP.md`, then `python3 scripts/gen_roadmap_copy.py` |
| `docs/planning/BOARD.md`, `docs/decisions/README.md` | keep the lines of both sides |
| `docs/dev/BOARD.md` (branch from before the move) | keep the stub; put the other side's lines into `docs/planning/BOARD.md` |
| a new file under `docs/dev/issues/` | `python3 scripts/planning/migrate_issues.py move`, then `frontmatter` |
| `docs/dev/*-known.txt` | keep the smaller set of exceptions, then run the check that reads the file |
