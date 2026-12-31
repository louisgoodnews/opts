---
id: ISS-232
type: task
title: "Gate: run only what the change touches, with targeted tests"
status: in-progress
resolution: null
priority: high
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [ce3bcc24]
labels: []
created: 2026-12-27
updated: 2026-12-27
---

# ISS-232: Gate: run only what the change touches, with targeted tests

| **Priority** | P1 |
| **Milestone** | none |
| **Status** | in progress 2026-12-27: code in `ce3bcc24`; open: full-run timing comparison (owner: no full gates) |
| **Area** | CI tooling (`scripts/local_ci.py`, `scripts/ci/`) |
| **Source** | [gate optimisation research](../../../dev/research/gate-optimisation-2026-12-27.md), option E |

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
