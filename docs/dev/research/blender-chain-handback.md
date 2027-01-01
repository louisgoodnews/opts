# Hand-back: Blender toolkit chain OPTS-210 to OPTS-214 (2026-12-27)

Branch `agent/blender-chain` from `origin/master` (`2ca2dacb`). Scope: the five tickets in order, each only after the previous one is merged.

## Dependency check at start

| Dependency | State on master | Used by |
| :--- | :--- | :--- |
| OPTS-207 (detect Blender version, range) | done, `66f8554c`, merged in `e275126d` | OPTS-211 |
| OPTS-208 step 1 (spec check) | merged, `e4d62f77` | OPTS-210, 211, 212, 214 |
| OPTS-208 step 2 (glTF export, AT1) | **not started, not on master** | OPTS-210, 213, 214 |
| OPTS-209 (module `28-assets`) | merged, PR #56 (`950a43d7`) | OPTS-210 |
| D1 (glTF only), D5 (Linux first) | accepted 2026-12-25 (strategy section 9) | OPTS-210, 212, 213 |

## Per ticket

| Ticket | Status | Commits | Reason |
| :--- | :--- | :--- | :--- |
| OPTS-210 fixtures `assets/test/bench/`, `expected.json` | **blocked, not started** | status row and board line only | The fixtures must come from the kit script (AT8). `sdk/kits/bench.py` has only the spec check; the glTF export is OPTS-208 step 2 and is not on master. No Blender binary is on PATH on this machine, so the export cannot run here either. Writing a `.glb` by hand would break AT8. |
| OPTS-211 `blender_run` and `asset_validate` | not started | none | Chain rule: the previous ticket must be merged first. |
| OPTS-212 SDK primer and size guard | not started | none | Same chain rule. |
| OPTS-213 glTF importer rules in Rust | not started | none | Same chain rule; also depends on OPTS-210 fixtures. |
| OPTS-214 module `29-blender-export` | not started | none | Same chain rule; also depends on OPTS-210. |

Commit hashes: see `git log` on `agent/blender-chain` for the status and board commit of this hand-back. No code was changed. No cargo was run. No Blender MCP tool was called.

## Checks run

Run by hand on the branch (no pre-commit hook in this clone, OPTS-245):

- `python scripts/test_local_ci.py`
- `python scripts/local_ci.py --only 10-hygiene,20-docs,25-structure,30-script-tests`

Results on the merge commit `9d7b76d6` (after master moved): `test_local_ci.py` OK; `local_ci.py` passed on all four modules, 0 failed, 0 skipped at module level (409 s, logs in `target/local-ci/20261227T074845Z-24372/`). An earlier run on `9bb10e33` also passed (18 tests OK; logs `target/local-ci/20261227T073801Z-22980/`). Inside the script tests some unittest cases report skipped (`test_linux_only` and `test_blender_detect` among them, 2 to 6 per module); these are unittest-level skips, not module skips. Not run: `28-assets`, `29-blender-export` and the `extra` group (not in the requested list, and only docs changed).

## What is open

1. **OPTS-208 step 2 (glTF export in `sdk/kits/bench.py`, AT1 SHA-256 equality).** This is the blocker for OPTS-210. Someone must own it, or the owner must decide to fold it into OPTS-210.
2. **A Blender binary on the test machine.** The export and the fixture generation need a user-installed Blender (D2). OPTS-207 records the version range (`sdk/blender_range.json`) but no real install was checked.
3. **OPTS-209 validator.** The npm `gltf-validator` package is not pinned yet (OPTS-209 status). AT2 and the validator half of AT4 need it. OPTS-209 also says its fixtures come from OPTS-210.
4. **OPTS-210 expected values.** `expected.json` needs the counts and bounds from the export, plus the D6 half-extents convention.

## Owner decisions still needed

- Whether OPTS-208 step 2 is a separate ticket (recommended) or part of OPTS-210.
- Which Blender version range to test on the first real install (OPTS-207, D3 follow-up).
- Confirm the D6 half-extents check in the game before the slice closes (strategy section 9).

## Merge

No code merged beyond the docs-only status change and this hand-back. The branch reached master by fast-forward (`HEAD:master`, from the worktree, because the main checkout was not reachable from the agent's sandbox). Master moved four times during the run; each time the branch was merged with master and the checks re-run. The last full run was on `c8961a21`, which is the pushed master head.
