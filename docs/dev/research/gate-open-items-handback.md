# Hand-back: open items of the gate hand-back (OPTS-232, OPTS-233, OPTS-234, OPTS-235)

Date: 2026-12-27. Branch `agent/gate-open-items`, from `origin/master` (`0a9553f3`). Decision flow: decision 0074;
merge into `master` after the local checks; no pull request, no GitHub CI. Source of the open items:
`docs/dev/research/gate-select-handback.md`, section "Owner decisions open".

## Commits

- `06a87d4e` feat(ci): shared threshold 40, cfg match in any/all/not, pinned test run (decisions 0090-0092) (OPTS-232).
  Code, tests, `CLAUDE.md` section 4 (threshold number), `scripts/ci/README.md`, decision records.
- `35ffcf9a` docs(board): start commits of OPTS-231 and OPTS-234 cited (OPTS-232).
- This file: its own commit (the hash is in the report to the owner, not here, because a file cannot cite its own commit).

## Item 1: shared-crate threshold

**Decision:** 40 (was 30). Record `docs/decisions/0090-gate-shared-crate-threshold-40.md`.

**Measurement** (manifests read by `scripts/ci/selection.py`, no cargo; a changed crate's closure is its
transitive dependents):

| Threshold | Shared crates (of 133) | Packages per change, mean |
| :--- | :--- | :--- |
| 10 | 65 | 66.9 |
| 20 | 55 | 57.8 |
| 30 (before) | 55 | 57.8 |
| 40 (chosen) | 19 | 31.3 |
| 50 | 7 | 23.5 |
| 60 | 3 | 21.1 |
| closure only, no widening | 0 | 19.5 |

- The threshold never drops a dependent: widening only adds packages. It decides how often a change runs the
  whole workspace. 40 keeps the wide run for the 19 most-depended-on crates (`opts-types` with 68 dependents, the
  `opts-omsi-*` readers, `opts-model`, `opts-core` with 40).
- The hand-back said 33 crates at 30; this count gives 55. The cause is not established.

**CLAUDE.md:** section 4, "40 or more dependents (decision 0090)". `scripts/ci/README.md` updated the same way.

## Item 2: commit-tier "test binaries"

**Decision:** keep. The commit tier compiles the test binaries of the selected packages and runs none. The merge
check runs every test of the selected packages. Record `docs/decisions/0091-gate-commit-tier-compiles-tests-merge-runs-them.md`.

- Code check: `scripts/ci/changed.py` `select()` takes the tier; the merge tier sets `CI_TEST_NO_RUN=0`, the commit
  tier `1`. `scripts/ci/checks/60-test.py` runs `cargo test ... --no-run` only when the variable is `1`. The merge check
  therefore runs the tests. No code fix was needed; the property was not tested, so a test now pins it
  (`changed.environment`, `scripts/test_local_ci.py` `test_the_merge_tier_runs_the_tests_and_the_commit_tier_does_not`).
- Not measured warm (the commit tier was measured cold only in the hand-back).

**CLAUDE.md:** section 4, commit tier and merge check sentences (decision 0091 cited; the merge check runs the tests).

## Item 3: `--os all` for cfg and manifest changes

**Decision:** keep. Record `docs/decisions/0092-gate-os-all-for-cfg-and-manifest.md`.

- Reason: `65-other-os` is the only check that compiles a `cfg(windows)` or `cfg(target_os = ...)` branch for another
  system; host clippy never does. A manifest change can add a target-only dependency.
- Cost: bounded by the selection (`-p` scope of the changed packages). **Not measured** (no cargo run in this task).
  The targets are installed here (`rustup target list --installed`: `x86_64-pc-windows-msvc`, `x86_64-unknown-linux-gnu`,
  `x86_64-apple-darwin`, and the `aarch64` ones), so the module runs and does not skip.
- **Gap found and fixed:** `CFG_OS` matched only `cfg(windows`, `cfg(unix` and `cfg(target_os`. `cfg(any(unix, ...))`
  and `cfg(all(target_os = ...))` were missed. The pattern now matches inside any, all, not, `cfg_attr`, `cfg!` and
  `target_family`. Test: `test_a_cfg_naming_an_operating_system_is_found_inside_any_all_and_not`.
- Known false positive, accepted: `feature = "windows-audio"` matches (a hyphen is a word boundary). One extra
  cross-clippy run.

**CLAUDE.md:** section 4 merge-check sentence (names any/all/not; cites 0092).

## Item 4: board start lines for OPTS-231 and OPTS-234

- OPTS-231 line now reads: started `2f9d0786` (`agent/gate-select`, the start commit of the gate batch with OPTS-232),
  opened in `9b51a275`. Done `ce3bcc24`.
- OPTS-234 line now reads: started `2f9d0786` (with OPTS-232, which it depends on; option H approved in `ffe67d44`).
  Done `ce3bcc24`.
- Both lines keep `[x]`. There was no separate start commit for OPTS-231 or OPTS-234 in git; the batch start
  `2f9d0786` is the one cited. The OPTS-232 line itself is `[~]` and was not changed.

## Checks

- `python scripts/test_local_ci.py`: 38 tests OK (was 36; +2: cfg matches, merge/commit environment).
- `python scripts/test_pr_lifecycle.py`: 35 tests OK.
- `python scripts/local_ci.py --only 10-hygiene,20-docs,25-structure,30-script-tests`: PASSED, 0 failed, 0 skipped
  (run on the working tree before commit `06a87d4e`; the files are the same as in that commit).
- Merge check `python scripts/local_ci.py --changed --strict` on `35ffcf9a`: PASSED, exit 0, 0 failed, 0 skipped.
  Base `origin/master`, 10 changed paths, packages `none` (no crate changed, so no cargo module).
  Modules run: 10-hygiene, 20-docs, 30-script-tests, 45-deny, 75-mdbook, 80-advisories, 88-secrets.
  Log folder: `target/local-ci/20261227T100239Z-22916/`.

## Modules not run

- By the merge check (not selected for these paths): 15-format, 25-structure, 28-assets, 35-shell, 40-lockfile,
  50-clippy, 55-check, 60-test, 65-other-os, 70-rustdoc, 82-workflows, 84-shellcheck, 86-unused-deps,
  90-hardware-targets. No Rust source changed in this branch, so no cargo module is selected.
- Not run by hand either: the full gate (owner: no full gates), and the commit tier (`--tier commit`) before
  each commit. The commit tier was not run here; it is a pre-commit step.
- No cargo run or build was made (task instruction). The cfg regex and the threshold are covered by unit tests only,
  and the threshold's effect on wall time is not measured.
- Gitleaks was added to PATH for the merge-check run only (the winget folder), as in the earlier hand-back.

## Files

- `scripts/ci/selection.py` (threshold, `CFG_OS`), `scripts/ci/changed.py` (`environment`), `scripts/ci/README.md`
- `scripts/test_local_ci.py` (3 new tests)
- `CLAUDE.md` (section 4)
- `docs/decisions/0090-*.md`, `0091-*.md`, `0092-*.md`, `docs/decisions/README.md`
- `docs/dev/BOARD.md` (OPTS-231, OPTS-234 lines)
