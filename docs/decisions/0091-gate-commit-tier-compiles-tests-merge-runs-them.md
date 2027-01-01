# 0091: The commit tier compiles the test binaries and runs none; the merge check runs every test of the changed crates

- **Status:** accepted
- **Date:** 2026-12-27
- **Decided by:** the decision agent of `agent/gate-open-items`, under the owner's blanket acceptance of 2026-12-27
- **Scope:** `CLAUDE.md` section 4 (commit tier, merge check); `scripts/ci/changed.py` (`environment`);
  `scripts/test_local_ci.py`; OPTS-235
- **Relates to:** [0089](0089-gate-change-based-selection.md) (the commit tier and the merge check)

## Context
The commit tier (`--changed --tier commit`) runs before each commit. It runs `60-test` with `CI_TEST_NO_RUN=1`:
the test binaries of the selected packages are built, nothing is run. The question was whether that is the right
"test binaries" rule.

## Decision
- The commit tier keeps `60-test` compile-only. It catches what breaks the build of a test (a moved path, a removed
  item, a changed signature), and it stays fast before each commit. It does not run tests.
- The merge check (`--changed --strict`, tier `merge`) runs every test of the selected packages:
  `CI_TEST_NO_RUN` is `0` there. Before this record this was true in the code but not checked by a test; the
  environment is now a function (`changed.environment`) with a test that pins both tiers.
- Runtime test failures are therefore found at the merge check, before the merge. They are not found at the commit.

## Consequences
- A commit can carry a failing test until its merge check; the merge check decides and must pass on the merged commit.
- The commit tier cost is not measured warm (OPTS-235 open item); the cold compile dominated the first run.
- The merge check's `60-test` runs the tests of the selected packages only (`CI_PACKAGES`), not the workspace,
  unless the change widens to the workspace (decision 0090).

## Alternatives considered
- Run the tests in the commit tier too: each commit would pay the full test run of the changed crates. Rejected:
  the merge check already runs them, and the commit tier's purpose is a fast pre-commit check.
