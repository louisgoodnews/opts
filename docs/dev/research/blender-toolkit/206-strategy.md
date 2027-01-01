# R-206: Strategy for the Blender agent toolkit

Story: [OPTS-206](../../../planning/issues/tasks/OPTS-206-implementation-options-and-the-first-slice.md) · Milestone [M-0201](../../../src/roadmap/phase-21/M-0201.md) · Epic [OPTS-200](../../../planning/issues/epics/OPTS-200-blender-agent-toolkit-epic.md) · Date 2026-12-25 (UTC).
Inputs: R-201 to R-205 in this directory, cited as `[R201 §x]`.

Tags: **[R]** = the research recommends it (owner sign-off still open where §5 says so). **[P]** = a proposal of this strategy, not verified by any run.

## 1. Summary

- **Build:** an agent writes a parametric Blender Python kit, runs it through a pinned Blender CLI in background mode inside a sandbox, exports glTF 2.0, and accepts the file only after validation. OPTS never writes or reads OMSI files.
- **Recommended path (Option A, §3):** Blender CLI, glTF export, Khronos validator plus an OPTS counts check [R]. Kits follow R205 A1, gated by R205 A8 [R].
- **First slice [P]:** one static bench with four parameters, exported as one `.glb`, checked by a new fast-group module `28-assets`.
- **Blocked until owner decisions (§5):** Blender licence path, Blender pin, Node in local CI, and the scenery bounding-box convention.

## 2. Architecture

### 2.1 Components

| Component | Research basis | Status |
| :--- | :--- | :--- |
| Control surface: pinned Blender CLI, `-b` with a script file (surface D); `bpy` wheel as fallback | [R201 §Recommendation] | [R] primary and fallback. Flag names unverified (R201 §What I could not verify). |
| Content-format brief: primer, index, one topic per content kind | [R202 §1, §2]; [R204 §SDK contents] | Facts [R]. The brief layout is [P]. |
| Export: Blender glTF 2.0 exporter to `.glb`; OPTS glTF importer later | [R203 §Export paths, path A] | [R]. The importer does not exist yet [R203 §What the repository has]. |
| Validation: Khronos glTF-Validator; OPTS importer rules; counts and bounds | [R203 §Validation, plan steps 1 to 2] | [R] for the plan. Counts reader is [P] (§4.5). |
| SDK packaging and safety: four tools, no-network sandbox, pins, size budget, licence rules | [R204 §Tool API, §Safety model, §Licensing] | [R] proposed in R204. |
| Parametric kits and checks: kit generator, validator gate, render compare later | [R205 §Ranking, Top 1 and Top 2] | [R] as recommendations. Render compare (A4) is out of the slice. |

### 2.2 Request flow

1. The agent calls `doc_read` or `doc_search` for the primer and the scenery topic [R204 §Tool API] **[R]**.
2. The agent writes two files into a new job folder: `spec.json` (the parameters) and a kit script, taken from `sdk/kits/` [P].
3. `blender_run` starts Blender in background mode with the pinned binary, no network, factory settings, and one writable folder. It writes `bench.glb` and a log with the SHA-256 of the script and of every output [R204 §Safety, §Determinism].
4. `asset_validate` runs the Khronos validator, then the counts and bounds check (§4.5). It returns rule-coded errors [R203 §Validation] **[R]**.
5. Only a file that passes can be promoted out of the job folder. A failed file returns its error list to the agent [R204 §Safety, row "malicious output"] **[R]**.
6. A human reviews the promoted file and commits the fixture and its expected values together [R203 §Validation, plan step 1] **[R]**.

Nothing in step 3 or 4 is run by `local_ci`. CI re-checks only committed fixtures [P, follows R203 plan].

## 3. Options compared

| Option | Cost | Risk | Clean-room exposure (ADR-0002) | Dependence on Blender GPL | Verdict |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A. Blender CLI background + glTF export + validators** [R201 D, R203 A] | Medium. Exporter exists; importer, sandbox and kits are new. | Sandbox untested on Windows and macOS [R204]. Flags unverified [R201]. | Low. No OMSI data; docs and own scripts only. | Calls a user-installed GPL binary as a separate program. Not bundled [R204 §Licensing]. Licence path open [R201 Q1]. | **Recommended.** |
| **B. Parametric kit in build123d, no Blender** [R205 A1] | Medium to high. Second toolchain; does not meet the request to use Blender. | Diverges from the Blender brief; Apache-2.0 per its docs, not checked here [R205]. | Low. | None for the kit. | **Fallback** if D2 rules out GPL-bound scripts. |
| **C. `bpy` wheel in the agent's Python** [R201 A] | Low to medium. Same API as the CLI. | Python pin conflicts between sources (§7). No Linux ARM or macOS Intel wheel [R201]. Wheels 200 to 380 MB per platform [R204 §SDK contents]. | Low. | GPL-3.0 on PyPI. Call it, never bundle [R204]. | **Fallback** for CI runners that cannot install a binary [R201]. |
| **D. Socket add-on or third-party MCP server driving a live Blender** [R201 B, C; R205 A7] | Low to start, high to govern. | Unauthenticated arbitrary code execution; cloud and telemetry tools [R201 §Surfaces]. Fails the safety requirement. | Medium. The add-on is GPL-3.0-or-later from v2.4.0; ADR-0002 bars porting its code. | Direct: the add-on is GPL. | **Rejected** for the pipeline. Human-only use at most [R201]. |
| **E. Native OPTS mesh writer from Blender** [R203 D] | High. Format not decided. | Format designed before any tool exists. Round trip R3 needs a `build` module [R203]. | Low. | None for the writer; Blender still needed if it generates the geometry. | **Later.** After the owner fixes the native layout (D1). |
| **F. OMSI `.o3d` writer** [R203 E] | Not costed. | Forbidden: ADR-0059 says OPTS never writes OMSI mesh files [R203 §Summary 1]. | **High.** A port of GPL add-on code would breach ADR-0002 [R203 path E]. | GPL add-on. | **Rejected.** |

**Recommendation: Option A, with B as the fallback if D2 goes against GPL-bound scripts.** Reasons:
- It is the only route with an existing standard validator (Khronos) [R203 §Validation].
- It uses the research already in hand: surface D, path A, and the validation plan [R201, R203].
- It opens no network port and writes only into a job folder [R204 §Safety].
- It needs no OMSI data, so clean-room exposure stays low [R202 §3; R205 header].
- Its GPL exposure is limited to calling a separate program the user installs, which is the position R204 takes. The legal read is still open (D2).

## 4. First vertical slice: one static bench

### 4.1 Scope [P]

A bench, not a bus shelter. A bench has fewer parts and one material, so it tests the whole chain with less risk. The shelter (glass panels, roof, several materials) becomes slice 2. Only one object type is in scope. No vehicles, interiors, skins, animation or LOD.

### 4.2 Input [P]

`spec.json`, in metres, Y-up:

```json
{"type": "scenery.bench", "length_m": 2.0, "depth_m": 0.5, "seat_height_m": 0.45, "slats": 6, "material": "wood_placeholder"}
```

The values are placeholders. R205 A2 says measured corpus dimensions were not read [R205 §What I could not verify], so the numbers come from the spec only. The `[boundingbox]` convention is open (D6). The script rejects any value outside a range set in the spec file [P].

### 4.3 Blender script [P]

`sdk/kits/bench.py`, run as:

`blender -b --factory-startup --python sdk/kits/bench.py -- --spec <job>/spec.json --out <job>/out/bench.glb`

- `--factory-startup` and the `--` separator come from R201 snippets only. They must be checked against the manual before S1 closes [R201 §What I could not verify].
- The script builds the slats and legs as boxes, applies all transforms, puts the origin at ground contact at the centre of the footprint [R203 §Validation, "pivot at ground contact"], and uses one material.
- Export uses the built-in glTF 2.0 exporter, +Y up, metres, with fixed options. Lists are sorted, and timestamps and absolute paths are stripped [R203 §Export paths A; R204 §Determinism].

### 4.4 Export [R, with P details]

One file: `bench.glb`, in the job's `out/` folder. No sidecar in the slice; keyword values (`friendlyname`, `groups`, `boundingbox`) are carried in the `expected.json` for the fixture until D1 is decided [P].

### 4.5 Validation [R plan, P additions]

- **V1, validity.** Khronos glTF-Validator reports zero errors [R203 §Validation; zero-error threshold is P].
- **V2, counts.** Vertices, triangles and material slots match `expected.json` exactly. The check reads the `.glb` JSON header with the Python standard library [P]. R203 plans to compare `opts-tools inspect` output, but R203 reports that `inspect` reads `.o3d` only, so this corrects the plan.
- **V3, units and pivot.** Lowest y is 0 within 1 mm. Footprint equals `length_m` × `depth_m` within 1 mm [P; R203 units rule].
- **V4, OPTS importer rules.** Deferred to S7. They include a triangle budget per object class, whose value is not in the reports [R203 §Validation].

### 4.6 Acceptance tests

- **AT1, determinism:** two runs of one spec give the same SHA-256 on the same OS [R204 §Determinism]. Cross-OS equality is not claimed.
- **AT2, validity:** V1 passes on the good fixture.
- **AT3, counts and bounds:** V2 and V3 match `expected.json`.
- **AT4, negative fixtures:** a broken `.glb` fails V1, and a bench built at 100 times scale fails V3. Both must name the rule that failed [R203 §Validation; R205 A2 cites the 2,000-unit door case from R205 §Approaches].
- **AT5, sandbox (Linux only):** a script that writes outside the job folder, or opens a socket, is refused [R204 §Safety]. No claim is made for Windows or macOS until tested.
- **AT6, skips:** with no Node, `28-assets` skips and names the reason; with `--strict` it fails [R203 plan 1; CLAUDE.md §4].
- **AT7, module test:** a test in `scripts/test_*.py` feeds a broken `.glb` and expects failure [R203 plan 6].
- **AT8, fixtures are clean:** the fixtures come only from the kit script. None is an OMSI file [ADR-0002; R204 §Licensing].

### 4.7 Checks in `scripts/local_ci.py` [P]

| Module | Group | Checks |
| :--- | :--- | :--- |
| `28-assets` (new) | `fast` | V1, V2, V3 on committed fixtures; AT4 negatives; AT6 skip rules. |
| `29-blender-export` (new) | `extra` | Re-export through the pinned Blender and compare counts with `expected.json`; skips with a named reason if no binary. Not a merge gate: `extra` runs only with `--all` [`scripts/local_ci.py` options]. |
| `30-script-tests` (existing) | `fast` | Unit tests for kit parameter checks and the counts reader. Pick-up of new test files is not verified. |
| `25-structure` (existing) | `fast` | 150-line limit for new source files, if it covers Python [CLAUDE.md §9; not verified]. |
| `10-hygiene`, `20-docs` (existing) | `fast` | Whitespace, links in this report and the SDK topic files. |
| `35-shell`, `84-shellcheck` (existing) | `fast`, `extra` | Any shell wrapper for `blender_run`. |

The `28-assets` module must not use Cargo and must run on Linux, macOS and Windows natively [R203 plan 5; the user's cross-OS request].

## 5. Owner decisions

1. **D1, slice output target.** Options: glTF `.glb` only; native OPTS mesh (blocked, R203 owner 1); OMSI `.sco` and `.o3d` (`.o3d` forbidden by ADR-0059). **Recommend** glTF only. *Reason:* the only path with a standard validator, and the native format is undecided [R203].
2. **D2, Blender licence path.** Options: call a user-installed binary and `bpy` only; also bundle them; get a legal read first. **Recommend** call only, never bundle, and a legal read before any SDK ships. *Reason:* R201 and R204 both find GPL, and the version is unresolved (GPL-2.0-or-later vs GPL-3.0).
3. **D3, Blender pin and upgrades.** Options: one pin per release, with SHA-256; a floating version. **Recommend** one pin per release, with the hash in the repo, and a maintainer signs off each upgrade. *Reason:* R201 Q2 and R204 Owner 3; output changes between releases [R203 §Validation].
4. **D4, Node.js in local CI.** Options: pinned Node and the npm `gltf-validator`; a Python or Rust validator (none is named in the reports); no validator. **Recommend** pinned Node, skip with a named reason, `--strict` fails. *Reason:* R203 Q4 is open, and skipping is the CLAUDE.md §4 rule.
5. **D5, platform gate.** Options: Linux first; all three OSes now. **Recommend** Linux first for Blender and the sandbox; the stdlib module runs natively on all three before the slice closes. *Reason:* R201 Q3 and R204 Owner 1 leave this open, and the user asked for any-OS checks.
6. **D6, scenery bounding-box convention.** Options: half-extents (the scenery page); full extents (the vehicle page); measured from the environment origin (R205 cites this). **Recommend** half-extents, as the scenery page states, and an owner check in the game before S2 closes. *Reason:* R202 G3 says the docs conflict and the code doubles the value; no source settles it.
7. **D7, kit language.** Options: Blender Python in the pinned binary; build123d (R205 owner 1). **Recommend** Blender Python for the slice. *Reason:* the request names Blender and it needs one toolchain. build123d stays the fallback if D2 rules out GPL-bound scripts (R204 Owner 2).

## 6. Implementation issues

Each is one line, with its dependency and its acceptance test. They are numbered S1 to S8 and have no ISS number.

- **S1. Pin the Blender CLI (version, SHA-256) and record the verified flags.** Depends on D3. Acceptance: the pinned binary's version matches the manifest on Linux; each flag used is recorded with its manual page.
- **S2. Bench kit `sdk/kits/bench.py`: spec check and glTF export.** Depends on S1, D6. Acceptance: AT1 (equal SHA-256 on two runs) and exit code 0.
- **S3. Module `28-assets` (fast): Khronos validator and stdlib counts and bounds.** Depends on D4. Acceptance: AT2, AT4, AT6, AT7 pass.
- **S4. Committed fixtures `assets/test/bench/` and `expected.json`.** Depends on S2, S3, D5. Acceptance: AT3 and AT8 pass; the expected file changes only in the same commit as its fixture.
- **S5. Tool wrappers `blender_run` and `asset_validate`: job folder, timeout, hash log.** Depends on S1, S2. Acceptance: AT5 on Linux.
- **S6. SDK primer, topic index and size guard.** Depends on S2, D1. Acceptance: always-loaded payload at most 16 KB, one topic at most 60 KB [R204 §Context budget]; `20-docs` passes.
- **S7. OPTS glTF importer rules in Rust (`build` group; fixture test in `CARGO_TARGET_TMPDIR`).** Depends on S4, D1. May move to slice 2. Acceptance: the importer accepts the good fixture and rejects the scale-fault fixture with a named rule.
- **S8. Module `29-blender-export` (extra): re-export and compare.** Depends on S2, S4. Acceptance: passes on the pinned Blender; without it, skips and names the missing binary.

## 7. Risks and what the research could not verify

Copied from the five reports, not new facts:

- **Blender manual unreachable.** CLI flags come from search snippets [R201 §What I could not verify].
- **Headless add-on, Windows and macOS runs untested** [R201]. No Blender was installed [R201, R203].
- **Release dates inconsistent** on the `bpy` page; pin by version, not date [R201].
- **Sandbox behaviour untested** (no-network, subprocess blocking); auto-run flag unverified [R204 §What I could not verify].
- **Licences from memory or search only:** Blender GPL version; glTF add-on licence (Apache-2.0 from memory); Khronos validator licence file not read [R203]; Python and NumPy [R204]. `bpy` is GPL-3.0 per PyPI [R201, R204].
- **Engine features:** whether `bevy_gltf` is enabled; whether `opts-tools inspect` builds [R203].
- **Round trip R4 needs an installed game** [R203].
- **OMSI texture and frame rules:** the frame labels disagree (G1), winding has two rules (G2), the matrix chunk is undefined (G4). The glTF-to-OMSI mapping is untested [R202 §2].
- **Validator strictness:** the reader accepts trailing bytes and salvaged files; a validator must be stricter (G6, G7) [R202 §1.4].
- **Keyed `.o3d` governance** is not recorded in the doc set (G8, G9). The SDK must not decode or write keyed meshes [R202 §3].
- **Texture rules open:** Q-TX04, Q-TX05, Q-TX07 [R202 G11]. Runtime fallback beyond `.bmp` to `.dds` is unverified [R202 §4].
- **Corpus counts** were quoted, not recounted [R202 §4].
- **Render-compare thresholds** are not validated; calibration is needed [R205 §What I could not verify].
- **Generative 3D licences** (Hunyuan3D, TRELLIS) were not read file by file [R205]. They are out of this slice.

Conflicts found in this strategy [P]:

- **`bpy` Python pin.** R201 says version 5.3.1 supports Python 3.13 only. R204 says version 5.0.0 needs Python 3.11. Resolve before S1.
- **Bounding-box convention.** R202 G3 and the scenery page give half-extents. The vehicle page gives full extents. R205 A2 says measured from the origin. D6 decides it.
- **Count check.** R203 plans to use `opts-tools inspect` for glTF counts, but reports it reads `.o3d` only (§4.5).

## 8. Sources

Report files (this directory):
- [201-blender-control-surfaces.md](201-blender-control-surfaces.md)
- [202-opts-content-formats.md](202-opts-content-formats.md)
- [203-export-and-validation.md](203-export-and-validation.md)
- [204-sdk-packaging-and-safety.md](204-sdk-packaging-and-safety.md)
- [205-novel-approaches.md](205-novel-approaches.md)
- [README.md](README.md)

Repository files cited by the reports: ADR-0002 and ADR-0059 (`docs/src/adr/`); `docs/src/editor/content-assets.md`, `validation.md`, `files-and-fidelity.md`; `docs/src/formats/` (sco, o3d, bus, textures); `scripts/local_ci.py`, `scripts/ci/checks/`.

URLs cited by the reports (search snippets or unfetched pages unless noted in the report):
- https://github.com/ahujasid/blender-mcp and https://github.com/ahujasid/mcp-for-blender (R201)
- https://pypi.org/project/mcp-for-blender/, https://pypi.org/project/bpy/, https://pypi.org/project/bpy/5.0.0/, https://pypi.org/project/blendmcp/ (R201, R204)
- https://docs.blender.org/manual/en/latest/advanced/command_line/arguments.html and https://docs.blender.org/manual/en/dev/advanced/command_line/arguments.html (R201, R205)
- https://docs.blender.org/api/current/info_advanced_blender_as_bpy.html (R201)
- https://projects.blender.org/archive/blender-archive/blame/commit/c434782e3a853d4b245d5dd4e9af44d67559fb7b/tests/blender_as_python_module/import_bpy.py (R201)
- https://docs.blender.org/manual/en/latest/addons/import_export/scene_gltf2.html (R203)
- https://ecosystem.khronos.org/software-license/apache-2-0/ and https://raw.githubusercontent.com/KhronosGroup/glTF-Validator/main/README.md (R203)
- https://www.npmjs.com/package/gltf-validator (R203)
- https://extensions.blender.org/add-ons/batch-exporter/ (R203)
- https://devtalk.blender.org/t/about-licensing-google-v-oracle-and-blender-addons-is-this-true/18358/43 (R204)
- https://www.blender.org/support/faq/ (R204)
- https://projects.blender.org/blender/blender-manual/issues/104850 (R204)
- https://projects.blender.org/lab/blender_mcp/raw/branch/main/readme.md (R205)
- https://raw.githubusercontent.com/ahujasid/mcp-for-blender/HEAD/README.md (R205)
- https://huggingface.co/microsoft/trellis.2-4b, https://huggingface.co/JeffreyXiang/TRELLIS-image-large/raw/main/README.md, https://build.nvidia.com/microsoft/trellis/modelcard (R205)
- https://build123d.readthedocs.io/en/latest/ and https://github.com/gumyr/build123d (R205)
- https://polyhaven.com/license and https://polyhaven.com/faq (R205)
- https://www.github.com/madjin/awesome-cc0 (R205)
- https://rust-digger.code-maven.com/src/bevy-0.15.0/examples/app/headless_renderer.rs, https://docs.rs/bevy-sensor/0.8.1/src/bevy_sensor/render.rs.html (R205)
- https://github.com/ideamans/page-regression-tester, https://socket.dev/npm/package/jest-image-snapshot, https://www.testmuai.com/blog/ssim/ (R205)
- https://scancode-licensedb.aboutcode.org/tencent-hunyuan-3d-2.0-cla.html, https://huggingface.co/tencent/Hunyuan3D-2/blob/main/LICENSE (R205)
- https://docs-cortex.paloaltonetworks.com/r/Cortex-Cloud-Posture-Management/Cortex-Cloud-Application-Security/Open-source-software-license-categories (R205)

## 9. Owner decisions (2026-12-25)

The owner answered D1 to D7. The answers replace the recommendations in section 5.

- **D1, output target: accepted.** glTF is the slice output. No native format.
- **D2, Blender licence: accepted.** OPTS calls a user-installed Blender and never bundles Blender or `bpy`.
- **D3, Blender version: changed.** OPTS is not bound to one Blender version. The SDK detects the installed version, supports a stated range, and records the version in every export. This replaces the single pin and hash of S1.
- **D4, Node.js: accepted, with a version floor.** Any Node.js at or above the stated minimum is accepted. The acceptance rule is built into the check itself, so a newer Node needs no change to the repository.
- **D5, platforms: accepted.** Linux first for Blender and the sandbox; the stdlib module runs on all three OSes.
- **D6, bounding box: accepted.** Half-extents, as the scenery page states, with a check in the game before the slice closes.
- **D7, kit language: accepted.** Blender Python.

### Consequences for the implementation issues

- S1 (OPTS-207) becomes "detect and record the Blender version; declare the supported range", not "pin one version".
- The slice's exports record the Blender version and the glTF validator version in their manifest, so a result can be reproduced.
