# Hand-back: OPTS-208 step 2, glTF export of the bench kit (2026-12-27)

Branch `agent/iss208-step2` from `origin/master` (`1422c373`). Ticket: [OPTS-208](../../planning/issues/stories/OPTS-208-bench-kit-sdk-kits-bench.py-spec-check-and-gltf-export.md).
Scope: the export in `sdk/kits/bench.py` and its helpers. No Blender was run (none is installed here, and the Blender MCP tools were not used).

## Done

| Module | What it does | Runs without Blender |
| :--- | :--- | :--- |
| `sdk/kits/bench.py` | CLI: spec check (step 1), then `--out` runs the export, verifies it and prints its SHA-256. Blender's `--` argument separator is read. Exit codes: 0 ok, 1 spec invalid, 2 usage or unreadable, 3 no bpy, 4 export fails V2 or V3. | yes (exits 3 at the export step) |
| `sdk/kits/bench_geom.py` | Two legs and `slats` boards as boxes; names; expected counts, bounds and D6 half-extents; Y-up to Blender Z-up mapping. | yes |
| `sdk/kits/bench_bpy.py` | The only module that imports `bpy`: factory-empty scene, one material, one mesh per box, `bpy.ops.export_scene.gltf` (GLB). | no, needs Blender |
| `sdk/kits/bench_glb.py` | Stdlib GLB reader: header, JSON chunk, V2 counts, V3 bounds. Layout only; V1 is the validator (OPTS-209). | yes |
| `sdk/kits/bench_verify.py` | V2 counts and V3 pivot and footprint checks, each problem names its rule; SHA-256 of a file. | yes |

Commits on the branch:

- `0d5e7fa0` docs(sdk): OPTS-208 step 2 started on agent branch (status row and board line)
- `a17c7415` feat(sdk): bench kit glTF export, GLB reader and V2/V3 checks (code and unit tests)
- status and AT note in the ticket, and this hand-back (see `git log` on the branch for the final hashes)

Tests: `scripts/test_bench_export.py` (9), `scripts/test_bench_glb.py` (9), and the existing `scripts/test_bench_spec.py` (13) still pass. Synthetic `.glb` containers are built in memory in the tests; no `.glb` file is committed (AT8). Helpers are in `scripts/bench_testkit.py`.

Size: every new file is at most 150 lines, `bench.py` is exactly 150; no function is over 80 lines.

## Open (needs a Blender run)

1. **AT1, equal SHA-256 on two runs.** Run twice on a machine with Blender 4.x:
   `blender -b --factory-startup --python sdk/kits/bench.py -- --spec <job>/spec.json --out <job>/out/bench.glb`
   Both runs must exit 0 and print the same hash. **Not verified; left open.**
2. **Exporter option names** in `bench_bpy.py` (`export_format`, `export_yup`, `export_apply`, `export_extras`, `export_cameras`, `export_lights`, `export_animations`, `use_selection`) are from memory of the Blender 4.x manual. Check each against the installed Blender before AT1 counts as passed (S1 rule, strategy 206 section 4.3).
3. **Expected counts assume 24 vertices and 12 triangles per box** (one vertex per face corner, flat shading). The V2 check (`bench_geom.expected`) would fail on the real export if the exporter merges vertices differently. Confirm on the first run; if it differs, change `VERTICES_PER_BOX` in `bench_geom.py` and say why.
4. **AT8** (fixtures come only from the kit script): nothing committed in this step. It applies to the fixtures of OPTS-210, which stays blocked until item 1 is done.
5. **Half-extents (D6)** are computed as half of each axis size (`bench_geom.expected`). The owner check in the game is still open (strategy 206, section 9).

## Checks run

- `python scripts/test_bench_export.py`, `python scripts/test_bench_glb.py`, `python scripts/test_bench_spec.py`: all OK.
- `python -m unittest discover -s scripts -p "test_bench_*.py"`: 38 tests, OK.
- `python scripts/test_local_ci.py`: OK.
- `python scripts/local_ci.py --only 10-hygiene,20-docs,25-structure,30-script-tests`: the first run (on the ticket commit, before this hand-back existed) failed in `20-docs` on one relative link: the ticket's link to this hand-back. The other three modules passed. This hand-back file removes that break; the gate is run again on the final head, and its result is in the report.

## Not run

- The Blender run (open items 1 and 2) and anything that needs `bpy`.
- `28-assets`, `29-blender-export` and the `extra` group (not in the requested list; no fixtures or assets changed).
- No cargo, no build, no `gh` call, no pull request (as instructed). The four requested modules do not call cargo.
- `--os all` is not relevant: no `cfg` or dependency change.

## Merge

Merge to `master` by fast-forward from the agent branch, then push (decision 0074). `origin/master` was `1422c373` at the last check; if it moved, the branch is merged with it and the checks are run again on the merge commit.
