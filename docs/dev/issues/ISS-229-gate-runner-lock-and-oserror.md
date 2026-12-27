# ISS-229: Gate runner: take the build lock itself and survive console write errors

| **Priority** | P1 |
| **Milestone** | none |
| **Status** | in progress 2026-12-27 on `agent/gate-tooling` (from `origin/master`). |
| **Area** | CI tooling (`scripts/local_ci.py`, `scripts/ci/`) |
| **Source** | [gate optimisation research](../research/gate-optimisation-2026-12-27.md), options K and the OSError fix |

## Summary

`scripts/local_ci.py` runs the build modules without the build lock, so runs started outside `prflow` can run in parallel and exhaust memory (three runs on 2026-12-26 failed with rustc out-of-memory). Separately, `run_module` writes each output line to the console with an unguarded `print` (line 109). A closed or failing console raises `OSError [Errno 22]`, which ends the whole gate without a summary.

## Acceptance criteria

- The runner takes the build lock (`scripts/prflow/lock.py`) itself for every module that builds, so two runs cannot build at once, whoever starts them.
- A failing console write does not stop the run: the module log stays complete, the run continues, and `summary.txt` is always written (use `finally`).
- A test in `scripts/test_local_ci.py` simulates a closed console and checks that the summary is written and the run reports a result.
- The fail-on-parent rule (BOARD DoD 10): record the failure of the old runner in the commit body.
