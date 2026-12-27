# ISS-232: Gate: run only what the change touches, with targeted tests

| **Priority** | P1 |
| **Milestone** | none |
| **Status** | in progress 2026-12-27 on `agent/gate-select` (worktree): option E accepted by the owner; ISS-229 and ISS-230 done. |
| **Area** | CI tooling (`scripts/local_ci.py`, `scripts/ci/`) |
| **Source** | [gate optimisation research](../research/gate-optimisation-2026-12-27.md), option E |

## Summary

The owner asked for a gate that runs on what changed. The full workspace gate takes 1 000 to 3 000 s. Plan:

1. A path map from the diff (`git diff --name-only origin/master...HEAD`) to crates and modules.
2. Build and test only the affected crates (`cargo test -p <crate>`), plus their reverse dependencies.
3. Doc, format and structure checks run for the changed files only.
4. Secret scanning (`88-secrets`), dependency advisories (`80-advisories`) and `cargo deny` (`45-deny`) run on every commit regardless of the diff. They are security controls and are not skipped.
5. A change to the workspace manifest, the lockfile, a build script or a shared crate widens the set to the whole workspace automatically.

## Acceptance criteria

- The selection rule is tested with fixtures (`scripts/test_local_ci.py`): a change to one crate selects that crate and its dependents, a manifest change selects everything.
- Measured on a real single-crate change: wall time against the full run, same commit.
- The hand-back names every module that was not run and why.
