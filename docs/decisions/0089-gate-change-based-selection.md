# 0089: The merge check runs what the change touches; no full gate; commit tier and hook evidence

- **Status:** accepted
- **Date:** 2026-12-27
- **Decided by:** the project owner (2026-12-27: options D, E and H accepted; "no full gates any more";
  CLAUDE.md changes that make the build and verification faster or more modular are accepted without sign-off)
- **Scope:** `CLAUDE.md` sections 2 and 4; `CONTRIBUTING.md` pre-merge line; `scripts/ci/README.md`; tickets OPTS-231 to OPTS-235
- **Supersedes:** the full merge gate (`--all --os all --strict`) of [0074](0074-worktree-merge-flow.md), section "Decision", step 3

## Context
The full workspace gate took 1 000 to 3 000 s and ran on every merge. Most changes touch one or two crates.

## Decision
- The merge check is `python scripts/local_ci.py --changed --strict` on the exact commit to merge. It runs
  the modules of the changed paths and `cargo test -p` for the changed crates and their dependents. A
  manifest, lockfile, build script or shared crate runs the whole workspace.
- The commit tier (`--changed --tier commit`) runs before each commit that is going to be merged, without
  running tests. It never decides a merge.
- The merge check reuses the result of the pre-commit hook for modules 15, 50 and 70 only when the tree hash is
  the same.
- Modules that do not build run beside the build chain, which holds the build lock for its whole run.
- `88-secrets`, `80-advisories` and `45-deny` run on every gate.

## Consequences
- The rules of CLAUDE.md section 4 describe this tooling. The commit hook rule is removed (the hook is not installed, decision 0077).
- Not every change is tested in the whole workspace; a change that breaks a crate outside its dependents is
  found by the next gate that selects that crate.
- Measured numbers and open items: `docs/dev/research/gate-select-handback.md`.

## Alternatives considered
- Keep the full gate on every merge. Rejected by the owner: too slow for the agent workflow.
- Skip the merge check for commits without tests. Rejected: the merge check still runs the selected checks.
