# R-203: Export and validation pipeline for Blender assets

| Field | Value |
| :--- | :--- |
| **Story** | [OPTS-203](../../../planning/issues/tasks/OPTS-203-export-and-validation-pipeline.md) |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Status** | research complete; no code, no format change |
| **Clean room** | Read only `docs/src/`, the Rust readers and the CI scripts. No OMSI binary, string dump or asset was used (ADR-0002). The community Blender add-on was not opened. |

## Summary

1. OPTS has readers for `.o3d` (`crates/opts-omsi-binary/src/formats/o3d/`, `crates/opts-bevy/src/model/o3d_loading/`) and no writer. [ADR-0059](../../../src/adr/0059-native-formats-read-only-omsi.md) says OPTS never writes OMSI mesh files, so a "native `.o3d` writer" in OPTS-203 must mean a native OPTS mesh format, whose layout the owner has not decided.
2. The only export path that needs no new decision is Blender → glTF 2.0 (Blender's built-in exporter) → an OPTS glTF importer. That importer is specified in [content-assets.md §1](../../../src/editor/content-assets.md) but does not exist in the crates yet.
3. The local CI checks code. No module today checks the content of an asset file, so a passing gate says nothing about a new model.
4. The plan adds one asset module to the `fast` group. It uses Python standard library code for orchestration, the Khronos glTF-Validator (Apache-2.0) for glTF, and the OPTS importer for everything else. The same command runs on Linux, macOS and Windows.
5. **Recommendation:** make glTF the first export path, validated by the Khronos validator and then by the OPTS importer. Do not write OMSI `.o3d` files. Build the native writer only after the owner fixes the native mesh layout.

## What the repository already has

| Item | Where | State |
| :--- | :--- | :--- |
| `.o3d` reader (chunks, faces, vertices, materials, matrix, bone weights, header) | `crates/opts-omsi-binary/src/formats/o3d/` (`parse`, `chunks`, `index`, `vertex`, `material`, `exact`, `audit`) | Exists. Fuzz smoke test `crates/opts-omsi-binary/tests/fuzz_smoke.rs`. |
| Loader validation after parse (encryption key, vertex layout, plausible extent) | `crates/opts-bevy/src/model/o3d_loading/validate.rs` | Exists. Runs in the engine, not as a CI check. |
| Inspect command (`opts-tools inspect <file>`) | `crates/opts-tools/src/inspect.rs` | Exists. Prints vertex, triangle and material counts. It reaches the reader through the temporary `opts-core` facade, which `CLAUDE.md` section 9 says is to go. |
| `.o3d` / `.x` writer | none | Does not exist, and ADR-0059 forbids an OMSI writer. |
| Native mesh format | not decided | [content-assets.md §1](../../../src/editor/content-assets.md) marks the layout ❓ open. |
| glTF or FBX reader or writer in OPTS crates | none found | The `gltf` crate and `bevy_gltf` appear in `Cargo.lock` as Bevy's own loader. I did not confirm that opts-bevy enables them. |
| `opts-tools convert --output <gltf>` | none | Open in [ROADMAP.md](../../../../ROADMAP.md) (M-0030). |
| Round-trip rules R1 to R4 | [files-and-fidelity.md §5](../../../src/editor/files-and-fidelity.md) | Specified. R3 (native binary) and R4 (import equivalence against OMSI) are not implemented. R4 needs an installed game. |
| Golden or fixture assets | none | No `.o3d`, `.gltf`, `.glb` or `.blend` file is tracked in the repository. |
| Local CI | `scripts/local_ci.py`, `scripts/ci/checks/` | 21 modules in groups `fast`, `build`, `os`, `extra`. Only `28-assets` (fast, OPTS-209) reads asset content, and only glTF fixtures. |
| Asset checker for glTF | `scripts/asset_check.py` (rules V1 to V3), `sdk/asset_validate.py` (`glb` only) | Exists. See "Validation per export path" below. |

## Export paths

| Path | What it preserves | What it loses | Licence | Effort |
| :--- | :--- | :--- | :--- | :--- |
| **A. Blender built-in glTF 2.0 exporter → `.glb` → OPTS glTF importer** (recommended) | Positions, normals, UVs, PBR material values, texture references, skins and animations. Units in metres and a fixed Y-up frame. | OMSI-only keywords (`[matl_*]`, `[boundingbox]`, LOD, script bindings). These must come from the object wizard, not the mesh file. Blender-specific data such as modifiers, which must be applied first. | Blender is GPL-2.0-or-later. The glTF add-on is, to my knowledge, Apache-2.0 (not confirmed by my search). The export is data, so the output carries no licence obligation. | Medium. The importer (§1 of content-assets) is new work. The exporter is already there. |
| **B. Blender OBJ exporter (+ MTL) → OPTS OBJ importer** | Geometry, object groups and UVs. Material names and basic colours through MTL. | Skins, bone weights, PBR channels, animation, multiple UV sets. | Blender built-in exporter, GPL-2.0-or-later. | Low. OBJ import is already in the §1 spec. |
| **C. Blender FBX exporter → FBX → OPTS FBX importer** | Skins and animation, in principle. | Axis and unit conversion varies by exporter setting, so the result is less predictable than glTF. There is no FBX reader in the repository, and one FBX file in the OMSI corpus is a source model only (inventory). | Built-in exporter, GPL-2.0-or-later. FBX SDK is a separate proprietary dependency and must not be added. | High. Needs a reader and the SDK question answered. Low value over A. |
| **D. Native OPTS mesh writer from Blender (Python writes the native format directly)** | Everything the native format stores (vertices, faces, material slots, bone weights, no matrix applied). Round trip under R3. | Nothing, once the format exists. The cost is the format itself. | OPTS-owned. | High, and blocked until the owner decides the native mesh layout (content-assets "❓ open"). |
| **E. OMSI `.o3d` writer** (community Blender add-on style) | Compatibility with the game's own file. | Forbidden: ADR-0059 says OPTS never writes OMSI mesh files. The known add-on is GPL, and ADR-0002 limits reading it to format structure, so a port would breach clean-room rules. | GPL for the community add-on (not checked in this session). | Not recommended. Out of scope. |

**Notes on the table.** The glTF path (A) is the only one where an external, standard validator exists. Path D is the only one that could keep every OPTS-specific field, so it is the long-term target once the format is decided. Paths B and C are fallbacks only.

## Validation

### Validation per export path

Each path states the check that must pass before its result is accepted. Choices marked **Proposal** are made by this report and are not yet confirmed by the owner.

**A. Blender glTF → `.glb` → OPTS importer.**
Validation: V1 validity (Khronos glTF-Validator, npm `gltf-validator`, version pinned in `scripts/asset_check.py`), V2 counts and V3 units and pivot (`scripts/asset_check.py counts`). Module `28-assets` runs them in the `fast` group (OPTS-209). V1 needs Node.js; without it the module skips with a named reason, and `--strict` fails. The OPTS importer rules (V4: triangle budget, degenerate triangles, units, pivot at ground contact) are not built yet and are deferred to strategy S7. Until V4 exists, a result is accepted when V1 to V3 pass.

**B. Blender OBJ (+ MTL) → OPTS OBJ importer.**
Validation: none exists. `sdk/asset_validate.py` accepts only `glb`, and no OBJ checker is in the repository. **Proposal (P-B):** a standard-library OBJ rule set added to `scripts/asset_check.py` and module `28-assets`, so it runs the same on Linux, macOS and Windows:
- O1 syntax: every line is blank, a comment, or one of `v`, `vt`, `vn`, `f`, `o`, `g`, `s`, `usemtl`, `mtllib`. Any other keyword fails and names the line number.
- O2 numbers: every coordinate is a finite number.
- O3 indices: every face index resolves to an existing `v`, `vt` or `vn` (a negative index counts back from the end), and every face has at least three vertices.
- O4 materials: each `mtllib` file exists, and each `usemtl` name is defined in one of them.
- O5 counts and bounds: vertices, triangles (after fan triangulation) and material slots equal `expected.json`, and the bounds follow V3.
Negative fixtures: a face index one past the last vertex must fail O3, and an undefined `usemtl` must fail O4. The checker is not written. Until it is, a path B result is not accepted. Open item OI-2.

**C. Blender FBX → FBX → OPTS FBX importer.**
Validation: none. This report names no free FBX validator. The reference FBX checker is Autodesk's FBX SDK, which is proprietary, and this report says it must not be added. No open-source FBX validator was found in the repository, and none was verified outside it. Path C stays **unvalidated**, so a path C result is not accepted. Open item OI-1.

**D. Native OPTS mesh writer.**
Validation: round trip R3, `parse(write(parse(b))) == parse(b)` ([files-and-fidelity.md §5](../../../src/editor/files-and-fidelity.md)). It is not written yet. It becomes a `build` module once the owner fixes the native layout (owner decision 1). Until then no path D result exists, so none is accepted.

**E. OMSI `.o3d` writer.**
Validation: not applicable. ADR-0059 forbids the path, no writer is built, and so no result is produced or accepted. R4 (import equivalence) is not a check for this path.

**Open items from this section.**
- **OI-1 (path C, FBX): no free validator.** Needed: either the owner approves a checker after its licence is read, with any SDK installed by the user and never bundled, or the owner drops path C from the plan. Until one of these is decided, path C is unvalidated.
- **OI-2 (path B, OBJ): rule set not built.** Needed: the owner confirms rules O1 to O5 (Proposal P-B), and a `28-assets` change adds them with negative fixtures.

### What each validator proves

| Check | What it proves | What it cannot prove |
| :--- | :--- | :--- |
| Khronos glTF-Validator (A) | The file is valid glTF 2.0: accessor types, buffer lengths, required attributes, index ranges, material and texture references, and normals that are unit-length and finite. | That the mesh is right for OPTS: scale, pivot, winding for the game frame, budgets, or the look in game. |
| OPTS glTF importer checks (A, specified in content-assets §1) | Triangle count and vertex budget per object class; degenerate and flipped triangles; non-manifold edges for collision meshes; UV range; units (a 2 m door at 2,000 is flagged); pivot at ground contact. | That the output renders correctly, or that a game asset is accepted by OMSI-era rules. |
| Round trip R3 (native binary, D) | `parse(write(parse(b))) == parse(b)`: the native writer and reader agree. | Anything about the source Blender scene. |
| Import equivalence R4 (against OMSI) | The native copy loads the same data as the OMSI reader. Needs an installed game. | Any new asset, which has no OMSI original. |
| `opts-tools inspect` on an `.o3d` | The file parses with the real reader and the summary counts are printed. | It does not compare with an expected value, so it is a smoke test only. |
| Reader fuzz smoke (`fuzz_smoke.rs`) | The `.o3d` reader does not panic on malformed input. | Correct decoding of valid input. |
| Existing CI modules (`fast`, `build`, `os`, `extra`) | Hygiene, formatting, docs links, structure limits, Python script tests, shell syntax, lockfile, licences, Clippy, tests, rustdoc, mdBook, advisories, workflow lint, unused dependencies, secrets. | Anything about asset content. Clippy on other systems (`--os`) checks compilation only; nothing runs there. |

### Gap

Only glTF fixtures are read (V1 to V3, module `28-assets`). Nothing reads an OBJ or FBX file, and the OPTS importer rules (V4) are not built. A broken OBJ, an asset 100 times too large in an OBJ file, or a flipped pivot in an FBX file would pass every module. The round-trip rules R3 and R4 exist only as text in files-and-fidelity.md, and R4 needs a game install that CI does not have.

### Proposed validation plan (runs under `scripts/local_ci.py`)

Status: item 1 exists on master as `scripts/ci/checks/28-assets.py` (OPTS-209). The text below is the plan as first written, kept for the record.

1. **New module `scripts/ci/checks/28-assets.py`** with `# group: fast` (no compile). It is Python standard library only, so it runs the same on Linux, macOS and Windows.
   - Finds the asset fixtures under `crates/<asset-fixtures>/` (new, committed). They are generated in the repo from Blender scripts and contain no OMSI content.
   - For each `.glb` runs the Khronos glTF-Validator. The validator comes from the npm package `gltf-validator` (Apache-2.0 per the npm listing), with the version pinned in a lock file. If `node` is missing, the module **skips with a named reason**, and `--strict` turns that into a failure. This is the rule in CLAUDE.md section 4 for skipped modules.
   - Compares the counts that `opts-tools inspect` prints against expected values in a committed JSON file next to each fixture (vertices, triangles, material slots, bounding box within a tolerance). The expected file is updated only in the same commit as the asset.
2. **Build group addition** (only in the cargo-running part): run the OPTS importer's unit tests and a fixture test that loads each `.glb` through the importer. This uses `env!("CARGO_TARGET_TMPDIR")` for scratch files (CLAUDE.md section 3).
3. **Blender export test (optional, `extra` group).** Runs `blender -b --python <script>` to export the fixtures again and compares the output bytes' counts with the committed expectations. If Blender is absent it skips with a named reason. This is not a merge gate, because Blender's version changes its output.
4. **Round trip R3** is added when the native format exists (path D). It is a `build` module, not a `fast` one.
5. **Cross-OS run.** Each OS runs `python scripts/local_ci.py` natively, so modules 1 and 3 run on that OS. The `--os all` option adds Clippy for the other targets. It compiles nothing for the asset path and is not a run check.
6. **Tests for the module itself.** `scripts/test_local_ci.py` must still pass, and the new module needs a test in `scripts/test_*.py` that feeds a broken `.glb` and expects failure. This follows the rule that a new module comes with its test.

### What the plan cannot prove

- That a model looks right, sits on the ground, or drives correctly in the game.
- That the scale is right for each object class. The check only compares against the expected values the author wrote.
- Licence and provenance of textures or models supplied by a user.
- Performance on the owner's hardware.

## Recommendation

1. **Use path A first.** Blender's glTF exporter writes the file, the Khronos validator checks it, and the OPTS importer (content-assets §1) checks it for OPTS rules. No OMSI writer.
2. **Add module `28-assets` to the `fast` group** and keep the cargo-based checks in `build`. Both run on Linux, macOS and Windows through `scripts/local_ci.py`.
3. **Decide the native mesh layout** (owner item 1) before building path D. Its round trip R3 becomes a `build` module at that point.
4. **Keep path E out.** ADR-0059 and ADR-0002 rule it out, and the GPL add-on cannot be used as a source.
5. **Name the asset rules in the module.** Each check's message should cite the content-assets section it enforces, so a failure can be traced to a rule.

## Owner decisions

1. **Native mesh layout.** Required for path D and for R3. Until it is set, path A is the only export.
2. **Is glTF the agent's export format?** This is the recommendation. Confirm it, so the importer is scheduled.
3. **Does CI need Blender?** Proposed as optional, in `extra`. Confirm that a skip is acceptable on machines without Blender.
4. **Node.js as a dev tool.** The Khronos validator is an npm package. Confirm that Node.js and the npm package are allowed in the local CI, or name a Python or Rust alternative.
5. **Fixture location and size.** Confirm that small generated fixtures may be committed under a new `crates/` or `assets/test/` folder.

## What I could not verify

- **Licences.** The search for the glTF add-on's licence found no source that states it. I give Apache-2.0 from memory and it must be checked in the add-on's `LICENSE` file. Blender's GPL-2.0-or-later is also from memory. The Khronos validator's Apache-2.0 is supported by npm and mirror listings, but I did not read its `LICENSE` file. The community `.o3d` add-on's licence was not checked and was not opened.
- **Blender version behaviour.** I did not run Blender, so the exporter's output for the fixtures, and whether it changes between releases, is unverified.
- **Whether `bevy_gltf` is enabled** in opts-bevy's features. The lock file shows it, but I did not inspect the feature set.
- **Whether the `opts-tools inspect` path builds.** It goes through the `opts-core` facade. I did not compile it, per the brief.
- **Round trip on real data.** R4 and any OMSI-based corpus test need an installed game, which I did not use.
- **Runtime of the proposed module** and whether `--os` clippy for macOS and Windows targets is installed on each machine.

## Sources

Repository:
- [content-assets.md](../../../src/editor/content-assets.md) (§1 meshes, import and writing rules, checks)
- [files-and-fidelity.md](../../../src/editor/files-and-fidelity.md) (§5 round-trip rules R1 to R4)
- [ADR-0059](../../../src/adr/0059-native-formats-read-only-omsi.md) (native formats, OMSI read-only)
- [ADR-0002](../../../src/adr/0002-clean-room-policy.md) (clean-room policy)
- `crates/opts-omsi-binary/src/formats/o3d/mod.rs`, `crates/opts-bevy/src/model/o3d_loading/validate.rs`, `crates/opts-tools/src/inspect.rs`, `crates/opts-core/src/lib.rs`
- `scripts/local_ci.py`, `scripts/ci/README.md`, `scripts/ci/checks/65-other-os.py`
- `scripts/asset_check.py` (V1 to V3), `scripts/ci/checks/28-assets.py`, `sdk/asset_validate.py`, `sdk/topics/validation-rules.md`
- [ROADMAP.md](../../../../ROADMAP.md) (M-0030 glTF export, open)

External (searched in this session; licence claims partly from memory, see "What I could not verify"):
- Blender manual, glTF 2.0 add-on: https://docs.blender.org/manual/en/latest/addons/import_export/scene_gltf2.html (search returned the manual pages, no licence text)
- Khronos glTF-Validator, Apache-2.0 per the Khronos ecosystem page: https://ecosystem.khronos.org/software-license/apache-2-0/ and https://raw.githubusercontent.com/KhronosGroup/glTF-Validator/main/README.md
- npm package `gltf-validator`: https://www.npmjs.com/package/gltf-validator
- Blender add-on listing pages that state GPL for third-party exporters (not the built-in exporters): https://extensions.blender.org/add-ons/batch-exporter/
