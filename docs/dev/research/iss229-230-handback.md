# Hand-back: OPTS-229 and OPTS-230 (gate runner lock, console errors, duplicate steps)

Date: 2026-12-27. Branch: `agent/gate-tooling`, from `origin/master` (`950a43d7`).

## Commits

- `bdac26b1` fix(ci): gate runner takes the build lock and survives console write errors (OPTS-229).
  Also carries the OPTS-229 and OPTS-230 ticket files, the research doc and the board block (they were
  only on `agent/process-worktree-merge`, not on `origin/master`).
- `c2ac1886` chore(ci): one rustfmt check for the workspace, and no second clippy run for this system (OPTS-230).
- Final commit: ticket status rows and board lines `[x]` for both, plus this file.

- Merges of `origin/master`: `201260ec` moved master during the work, then `9a924ff7` (merges
  `68be34ff` and `26b2ead0` on this branch, final head is the last commit of this branch). One
  add/add conflict in the OPTS-229 and OPTS-230 ticket files (master had the same tickets with status
  "open"): this branch's files kept; BOARD.md conflict resolved, master's gate block kept with the two
  closed lines of OPTS-229 and OPTS-230.

## What changed

- OPTS-229: `scripts/local_ci.py` takes prflow's build lock (`OPTS_BUILD_LOCK`, else the git common
  dir's `prflow/build.lock`) per module of group `build` or `os`, and per module with `# builds: yes`
  (90-hardware-targets). `echo()` ignores console write errors; the summary is written in `finally`;
  an interrupted run is FAILED. `scripts/prflow/gate.py` sets `OPTS_BUILD_LOCK_HELD=1` for its child
  run, which already holds the lock (without it the child would wait for its own parent and hang).
- OPTS-230: `15-format.py` runs `rustfmt --check --edition <e>` over the target source files of the
  workspace members (from `cargo metadata`), in groups of 60. `65-other-os.py` no longer runs clippy
  for this system; the module logs that 50-clippy covers it. `55-check.py` is unchanged.

## Tests of the runner (fail-on-parent, BOARD DoD 10)

On the parent commit the two new tests fail (recorded in the commit body of `bdac26b1`):
- closed console: `AssertionError: 'Local CI PASSED' not found` (summary has only the header).
- lock: `AssertionError: 'released-first True' not found` (the build module started while another process held the lock).

After the change: `python scripts/test_local_ci.py` → 18 tests OK.
`python scripts/test_pr_lifecycle.py` → 35 tests OK (after the gate.py change).

## Gate runs and results

- Full gate: NOT run (owner: no full gates any more).
- After the merges: `local_ci.py --only 10-hygiene,20-docs,25-structure` exit 0; `test_local_ci.py` 18 OK.
- `python scripts/local_ci.py --only 10-hygiene,15-format,20-docs,25-structure,30-script-tests` →
  PASSED in 129 s, 0 failed, 0 skipped (log: `target/local-ci/20261227T064802Z-18040/`, run on `950a43d7`
  plus the working tree of OPTS-229/230; the module list is the same as on the two commits).
- Not run (no cargo, owner instruction): 28-assets, 35-shell, 40-lockfile, 45-deny, 50-clippy,
  55-check, 60-test, 65-other-os, 70-rustdoc, 75-mdbook, 80-advisories, 82-workflows, 84-shellcheck,
  86-unused-deps, 88-secrets, 90-hardware-targets. None was skipped; they were not started.
  Because 65 and 90 changed (the 65 step is removed, 90 has a new header), the builds were not checked here.

## Timings

- 15-format before (cargo fmt per package), same machine state, under the build lock: 151 s, exit 0.
- 15-format after (rustfmt groups): 16 s, exit 0. A badly formatted file fails the new check (checked by hand).
- 65-other-os: not measured (it compiles).

## Hooks and locks

- The git pre-commit hook is NOT active in this clone: `core.hooksPath` is unset and `.git/hooks`
  has only samples. Neither commit ran the hook's checks (clippy, rustdoc, links). Installing it
  (`scripts/install-hooks.sh`) changes shared git config and was not done. The owner needs to decide.
- Scratch wrappers `locked_gate.py` and `locked_cargo.py` (scratchpad) point at another worktree, and
  `locked_gate.py` holds the lock and then starts `local_ci.py`: since OPTS-229 that would wait for its
  own lock. Use `local_ci.py` directly; it takes the lock itself.

## Still open

- OPTS-231 (non-building modules beside the build chain) and OPTS-232 (change-based selection): not started.
- OPTS-233 and OPTS-234, OPTS-235: not started.
- Option L (parallel non-building modules) is not done; the runner is still sequential.
