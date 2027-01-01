---
id: OPTS-230
type: task
title: "Gate: remove the duplicate clippy run and the per-package format loop"
status: done
resolution: completed
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [c2ac1886]
labels: []
created: 2026-12-27
updated: 2026-12-27
---

# OPTS-230: Gate: remove the duplicate clippy run and the per-package format loop

| **Priority** | P2 |
| **Milestone** | none |
| **Status** | done 2026-12-27, commit `c2ac1886` (`agent/gate-tooling`). |
| **Area** | CI tooling (`scripts/ci/checks/65-other-os.py`, `15-format.py`) |
| **Source** | [gate optimisation research](../../../dev/research/gate-optimisation-2026-12-27.md), options A, B, C |

## Summary

Three cuts that do not lose coverage:

- A. `65-other-os` runs `cargo clippy` for this system again, although `50-clippy` already runs the same command. Up to 203 s under load.
- B. `55-check` repeats `cargo check` after `50-clippy`, which covers it for the standard features. It stays as the CI mirror (the workflow-mapping test needs it), but it must be cheap.
- C. `15-format` starts `cargo fmt -p` once per workspace package. Switch to one `rustfmt --check` over file groups (cargo fmt on all packages fails on Windows with os error 206).

## Acceptance criteria

- Timing before and after on the same machine state, both in the hand-back.
- Coverage unchanged: every workflow command still has a module (`scripts/test_local_ci.py`).
- No `SKIP` added.
