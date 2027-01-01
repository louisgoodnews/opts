# Hand-back: gate selection (OPTS-232, OPTS-235, OPTS-234, OPTS-231)

Date: 2026-12-27. Branch `agent/gate-select`, from `origin/master` (`49e65208`), merged with `origin/master`
(`58ce7b7c`) before the merge to master. Decision flow: decision 0074; merges straight into master, local
checks only (no GitHub CI, no pull requests).

## Commits

- `2f9d0786` docs(board): start OPTS-232 (status only).
- `ce3bcc24` feat(ci): change-based selection and gate tiers (OPTS-232). Carries the code of OPTS-232,
  OPTS-235, OPTS-234 and OPTS-231 in one commit: the modules were written together and share `local_ci.py`.
  It is not split per ticket; each ticket's behaviour is tested separately in `scripts/test_local_ci.py`.
- `6cf253f9` merge of `origin/master` (BOARD.md conflict: master's OPTS-233 line with decision 0078 kept).
- `63e3d935` docs: board lines, issue status rows and this file.
- `45f57614` merge of `origin/master` (second time: master moved during the work).
- `44ee7947` docs(process): CLAUDE.md section 4 and decision 0089 (OPTS-233).
- `78cf6070` docs(board): the commit of OPTS-233 cited (roadmap audit needs a resolvable hash).

Pushed to `origin/master` as `78cf6070` (a fast-forward from this branch, run from the worktree). The main
checkout at `C:/Users/LouisGoodnews/Documents/opts` is still on its old master: it needs
`git merge --ff-only origin/master` there (not done by this agent: worktree isolation).

## What was built

- **OPTS-232** `scripts/ci/selection.py`: `local_ci.py --changed` diffs HEAD against `origin/master` (else
  `master`, or `--base`). A crate selects itself and its dependents; the cargo modules then run
  `-p <crate>` (env `CI_PACKAGES`, read by `cilib.scope()`). Manifests, lockfile, `build.rs`, `.cargo/`,
  a path outside every crate, and a shared crate (30 or more transitive dependents) widen to the workspace.
  `10-hygiene`, `45-deny`, `80-advisories`, `88-secrets` always run.
  Threshold 30 is my choice: with 10 nearly every crate was "shared" (33 of 133 members have 30+ dependents).
  Owner decision: confirm 30.
- **OPTS-235** tier `commit` (`--changed --tier commit`): modules 10 to 50 without 55, plus 70, plus
  80 and 88 (always), plus `60-test` with `CI_TEST_NO_RUN=1` (test binaries built, nothing run).
  prflow: `advance` uses this tier; `--fast` is no longer a gate. `merge` is `--changed --strict`
  (CLAUDE.md section 2 says "local-ci exits 0 on the merged commit"; the selection decides which modules).
  The owner's "no full gate" instruction is applied: the merge is no longer `--all --os all`.
  Systems: a changed Rust file with `cfg(windows|unix|target_os`, or any manifest or lockfile change, adds
  `--os all` (CLAUDE.md section 4 rule, implemented in the selection).
- **OPTS-234** `scripts/ci/evidence.py`: in the merge tier of a clean tree, modules `15-format`,
  `50-clippy`, `70-rustdoc` are reused when `target/precommit-evidence/evidence.log` has a `result=pass`
  line with the same `tree=` as `HEAD^{tree}`. The line is written to the log of the module. Test: a
  real git repository changes a file, the old evidence no longer counts.
  The hook is not installed in this clone (decision 0077), so no evidence line exists: nothing is reused yet.
- **OPTS-231** `scripts/ci/runner.py`: non-building modules run in a second strand; the build chain takes
  the build lock once for its whole run (`OPTS_BUILD_LOCK_HELD=1` skips it). Console lines are prefixed
  with the module name in parallel mode. `--serial` is the old order, kept for measuring.

## Checks run

- `python scripts/test_local_ci.py`: 36 tests OK (new: selection rules, evidence, strands).
- `python scripts/test_pr_lifecycle.py`: 35 tests OK.
- `python scripts/local_ci.py --only 10-hygiene,20-docs,25-structure,30-script-tests`: PASSED, 0 skipped
  (run on `ce3bcc24` plus the working tree of the docs; log folder `target/local-ci/20261227T0712*`).
- Merge check `python scripts/local_ci.py --changed --strict` on `ce3bcc24`: PASSED, 0 failed, 0 skipped
  (10, 20, 30, 45, 75, 80, 88 ran; no crate changed on this commit, so no cargo module).
  Gitleaks is installed by winget but not on PATH: it ran with its folder added to PATH for this run only.
- No Rust source file changed on this branch, so no clippy or test run for a crate is part of the merge.
- Not run: the full gate (owner instruction); `locked_gate.py`; `local_ci.py --all`.

## Measurements

Measurement branch `agent/gate-select-measure` (temporary, deleted): one doc line in `crates/opts-benchmark`
(a leaf crate: the selection is one package). Same commit `6d5520b9` for every run. Caches of this
worktree were cold at the start.

| Run | Command | Result |
| :--- | :--- | :--- |
| before advance (OPTS-235) | `local_ci.py --fast` | exit 0, 112 s (compiles nothing) |
| commit tier, cold | `--changed --tier commit` | exit 0, 3335 s (first compile of all dependencies, incl. bevy and wgpu) |
| merge serial (OPTS-231 before) | `--changed --strict --serial` | 491 s; FAILED only because 88 skipped (no gitleaks on PATH) |
| merge parallel (OPTS-231 after) | `--changed --strict` | 225 s; FAILED only for the same skip |

Per module, merge serial / merge parallel: 15-format 30/20, 20-docs 18/13, 25-structure 12/11, 30-script-tests
80/99, 45-deny 11/27, 50-clippy 28/24, 55-check 92/14, 60-test 132/127, 70-rustdoc 36/44, 75-mdbook 15/11,
80-advisories 27/6, 86-unused-deps 8/9.

- OPTS-231: saving about 266 s in total. The quick strand's own time (about 187 s) is hidden under the
  build chain. Part of the gap is a cache artefact (55-check 92 s serial against 14 s parallel), so the
  conservative saving is about 190 s, far above the 60 s bar. Merged.
- OPTS-235: `--fast` 112 s against the commit tier cold 3335 s is not a fair pair (cold against warm
  cache). A warm commit-tier run was not done. Open: measure it (about the merge chain minus 60-test's run).
- OPTS-232: the wall time of the full workspace against the selected run was NOT measured: a full run is
  what the owner stopped (1 000 to 3 000 s). The selection is one package of 133 for this change, and the
  selected cargo run was 225 s warm for the whole merge, including the tests of that one crate.

## Modules not run and why

- 28-assets, 35-shell, 40-lockfile, 82-workflows, 84-shellcheck, 90-hardware-targets, 65-other-os, 55-check
  on the measured commit: not in the plan for a docs/script-only change (selection). 65 was not run in
  the measurement (no cfg in the change). The run of the merge check on `ce3bcc24` did not select them.
- 60-test and 50-clippy on `ce3bcc24`: no crate changed.
- 88-secrets skipped in the measurement runs only (gitleaks not on PATH). Gitleaks must be on PATH for
  the merge check on this machine (the winget folder is `Gitleaks.Gitleaks_Microsoft.Winget.Source_...`).
  The owner should confirm it is put on PATH or the install is repaired; otherwise every merge fails `--strict`.

## Owner decisions open

1. Shared-crate threshold: 30 transitive dependents (my choice). Lower values widen more changes.
2. Gitleaks on PATH on this machine (or a second install path in the scripts).
3. Whether `--os all` for cfg or manifest changes stays in the merge check (CLAUDE.md section 4 says so).
4. Hook evidence: the reuse does nothing until the pre-commit hook is installed (decision 0077 says it is not).
5. The commit tier runs `60-test` in compile-only mode: confirm this is the intended "test binaries" rule.

## Files

- `scripts/ci/selection.py`, `scripts/ci/changed.py`, `scripts/ci/runner.py`, `scripts/ci/evidence.py` (new)
- `scripts/local_ci.py`, `scripts/ci/cilib.py` (`scope()`), `scripts/ci/checks/50|55|60|65|70` (cargo scope)
- `scripts/prflow/gate.py`, `lifecycle.py`, `policy.py`, `cli.py`, README (modes `commit` and `merge`)
- `scripts/test_local_ci.py`, `scripts/test_pr_lifecycle.py`, `scripts/ci/README.md`

## OPTS-233: CLAUDE.md changes (owner blanket acceptance 2026-12-27)

Named as the owner asked. Decision record 0089 (`docs/decisions/0089-gate-change-based-selection.md`).
- CLAUDE.md section 2, step 3: the merge check is `--changed --strict`; the fixed list of commands is removed.
- CLAUDE.md section 2, the sentence on fast-forward merges and the commit hook: replaced by "the hook is not installed (decision 0077)".
- CLAUDE.md section 4 rewritten: title "Builds and gates" (no hook); the full test gate is replaced by
  the change-based gate, the commit tier, the merge check, hook evidence reuse (OPTS-234) and the parallel
  strands (OPTS-231); "CI always runs the tests" removed (no GitHub CI for agents); other rules kept.
- CONTRIBUTING.md pre-merge line: `local_ci.py --changed --strict` on the exact commit.
- docs/decisions/README.md: row for 0089.
