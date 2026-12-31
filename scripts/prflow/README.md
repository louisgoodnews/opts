# Local pull request lifecycle

`scripts/pr-lifecycle.py` moves a branch through its pull request: **open** (draft), **advance**
(commit gate, then ready for review), **merge** (merge gate on the exact commit, then merge) and
**reject** (a recorded reason, then close). Every step is gated by the local CI, `scripts/local_ci.py`,
run on the commit concerned. GitHub's own checks are not consulted: a local pass is the evidence.

AI agents use this tool for every pull request step. Do not open, merge or close a pull request by
hand, and do not wait for GitHub CI.

## Commands

```
python3 scripts/pr-lifecycle.py [--branch B] [--path P] [--dry-run] [--json] <command>

  open --title T --body-file F      draft pull request; the branch must be pushed and up to date
  advance                           commit gate on the head; on a pass, ready for review
  merge --confirm <12 chars of head> [--allow-skip MODULE ...]
                                    merge gate on the head, then merge that commit only
  reject --reason R                 comment with R, close the pull request, record R
  status                            the record and the live pull request state
  list                              every branch that has a record
```

Exit codes: `0` done, `1` refused (a rule failed or a gate failed, every reason is printed), `2` the
tool could not run (no git repository, `gh` not logged in, bad arguments).

Use `--dry-run` first. It runs every check and every read, and prints the GitHub writes it would
make, but writes nothing.

## What each step checks

- **Every step:** the branch starts with `agent/`; the base is `master`; no tracked changes; no
  attribution (Co-Authored-By, "Generated with", a model name) in any commit or the body.
- **open:** the branch is on origin at the local head; origin/master is an ancestor of the head;
  no open pull request exists yet.
- **advance:** the pull request exists, is open and has the local head; the commit gate passes on the
  exact commit. A failed gate is recorded and refuses the step.
- **merge:** the pull request is ready (not a draft), has the local head, and the merge gate passed
  on that commit. The gate runs now if no pass exists for the head. Every skipped module must be
  named with `--allow-skip`. The head and the pull request are checked again after the gate, before
  the merge.
- **reject:** a reason is required. A pull request that is still open gets a comment with the
  reason, and is closed.

## The gates

- `advance` runs `local_ci.py --changed --tier commit`: modules 10 to 50 and 70 for the diff, without
  running tests (`60-test` only compiles the test binaries of the changed packages). It never decides a merge.
- `merge` runs `local_ci.py --changed --strict` on the exact commit: the modules the diff touches, the tests
  of the changed packages and their dependents (the whole workspace for a manifest or a shared crate),
  and the other systems when CLAUDE.md section 4 asks for them. `--strict` fails a run with a missing tool.
  The rules are in `scripts/ci/README.md`, "Change-based selection".

A gate result counts only when the runner exits 0, its summary says PASSED for the same commit,
and no module failed. The full log is kept in `<git common dir>/prflow/gates/`, and the record names
its command. The runner is the same Python on every OS; `local-ci.sh` and `local-ci.ps1` only start it.

A build runs under one lock (`<git common dir>/prflow/build.lock`, or the path in
`OPTS_BUILD_LOCK`), so two gates never compile at once. The lock works on Linux, macOS and Windows.

## Running any command under the lock

`scripts/locked.py` runs a command under the same lock, from the folder it is started in:

```
python3 scripts/locked.py cargo test -p opts-l10n
```

It takes the lock file of `local_ci.py` (`scripts/prflow/lock.py`, `build_lock_file`). When the caller
already holds the lock (`OPTS_BUILD_LOCK_HELD` set), it runs the command without locking again. The
command always gets `OPTS_BUILD_LOCK_HELD=1`, so a nested `local_ci.py` does not wait for its parent.
It prints one line on stderr when it has to wait, returns the command's exit code, passes Ctrl-C on,
exits with 2 for an empty command and 127 when the program cannot be started. No shell is used, so
it works the same on Linux, macOS and Windows. `local_ci.py` needs no wrapper: it takes the lock itself.

## State and GitHub access

- The record of each branch is `<git common dir>/prflow/<branch with / as __>.json`. The common
  directory is shared by all worktrees and is never committed. The record holds the pull request
  number, the state (`local`, `draft`, `ready`, `merged`, `rejected`), every gate run, and the events.
- GitHub is reached only through `gh api` with JSON on stdin. `gh pr` and GraphQL are not used.
- The `merge` call names the head commit, so GitHub refuses the merge if the pull request has moved.
- Comments end with the project's footer; the tool adds it.

## Files

| File | Role |
|---|---|
| `scripts/pr-lifecycle.py` | Entry point |
| `scripts/prflow/cli.py` | Arguments, output, exit codes |
| `scripts/prflow/lifecycle.py` | The five steps and their order |
| `scripts/prflow/policy.py` | The rules, each returning a list of problems |
| `scripts/prflow/gate.py` | Runs the gate on one commit and judges the result |
| `scripts/prflow/gh.py` | `gh api` calls and dry-run |
| `scripts/prflow/git.py` | Read-only git queries |
| `scripts/prflow/store.py` | The per-branch record |
| `scripts/prflow/lock.py` | The cross-platform build lock |
| `scripts/test_pr_lifecycle.py` | Tests; run by the local CI's script-tests module |

## Limits

- The tests do not run the real CI or GitHub. The full gate takes a long time and needs the
  toolchain; a first real run should be a dry run on a branch that is not yet merged.
