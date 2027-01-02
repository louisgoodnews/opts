---
id: OPTS-232
type: task
title: "Gate: run only what the change touches, with targeted tests"
status: done
resolution: completed
priority: high
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [ce3bcc24]
labels: []
created: 2026-12-27
updated: 2027-01-02
---

# OPTS-232: Gate: run only what the change touches, with targeted tests

| **Priority** | P1 |
| **Milestone** | none |
| **Status** | done: selection tested with fixtures and the change-based run measured (19.4 s warm, one leaf crate); the full run is the estimate of 1,000 to 3,000 s (`ce3bcc24`, decision 0098). |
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

- [x] (`scripts/test_local_ci.py`) The selection rule is tested with fixtures (`scripts/test_local_ci.py`): a change to one crate selects that crate and its dependents, a manifest change selects everything.
- [x] (close-out note; decision 0098 option b) Measured on a real single-crate change: wall time against the full run, same commit.
- [x] (close-out note) The hand-back names every module that was not run and why.

## Decision brief (2026-12-31)

One open question: how is the "full-run timing comparison" acceptance met when the owner has ruled out full gates?

- **a. One timed full run, once, on the same commit.** Benefit: a real number. Cost: machine time. The gate note estimates 1 000 to 3 000 s (`docs/dev/research/gate-optimisation-2026-12-27.md:17`). Risk: low, but it contradicts the owner's "no full gate" decision unless the owner allows this one run.
- **b. Measure only the change-based run and take the full-run figure from the gate note, labelled as an estimate (recommended).** Benefit: no full gate. Cost: the acceptance wording is not met exactly. Risk: the speed-up is an estimate, not a measurement.
- **c. Drop the timing criterion.** Benefit: the ticket can close. Cost: no evidence of the speed-up. Risk: the claim is unsupported.
- **Evidence:** ticket lines 23 ("owner: no full gates") and 40 (acceptance, same commit); `CLAUDE.md` section 4 (owner decision 2026-12-27: no full gate); ticket line 13 (code in `ce3bcc24`).
- **Recommendation:** b. Option a only if the owner wants proof once.
- **If the owner defers:** the ticket stays in-progress. The code is already on the branch, so use of the gate is not blocked.
- **Owner needs:** choose a, b or c.

## Verification note (2027-01-02, branch `agent/verify-wave6`, origin/master `7865a60a`)

Still in-progress. Checked on master: `ce3bcc24` is an ancestor of origin/master. `python3 scripts/test_local_ci.py` exits 0 (41 tests, the selection rule included). Open: the acceptance "measured on a real single-crate change: wall time against the full run" has no measurement in the repository, and the owner has ruled out full gates (decision brief options a/b/c still need an owner choice).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Option b: measure the change-based run and cite the estimate of 1,000 to 3,000 s as an estimate; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Close-out (2027-01-02, swarm b09)

Change measured: the test change of `7574dabc` (`opts-gltf-rules`, one file) reverted in one commit on top of origin/master, `--changed --strict --base HEAD~1`, timed inside the build lock.

| Run | Wall time | Load (1, 5, 15 min) |
| :--- | :--- | :--- |
| first, dependencies not built for this tree | 41.7 s | 5.6, 4.5, 3.5 |
| warm | 19.4 s | 4.8, 4.4, 3.5 |
| full workspace gate (estimate, not measured) | 1,000 to 3,000 s | — |

Not run in the measured gate, because the diff does not touch them: `20-docs`, `28-assets`, `30-script-tests`, `35-shell`, `40-lockfile`, and the `os` and `extra` modules `65-other-os`, `75-mdbook`, `82-workflows`, `84-shellcheck`, `90-hardware-targets`. The crate measured has no dependents; a crate with many dependents takes far longer.
