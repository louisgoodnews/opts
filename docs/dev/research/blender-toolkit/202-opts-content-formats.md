# R-202: What an agent must know about OPTS content formats

Story: [OPTS-202](../../../planning/issues/tasks/OPTS-202-opts-content-formats-an-agent-must-know.md). Milestone [M-0201](../../../src/roadmap/phase-21/M-0201.md).
Method: project docs under `docs/src/formats/`, `docs/src/architecture/`, `docs/src/editor/` and `docs/dev/research/`, plus reader and importer code. No OMSI binary was opened, no `strings` was run, and no asset was copied (ADR-0002). Nothing was built or run. Paths are relative to the repository root.

## Summary

1. Five content kinds: meshes (`.o3d`, `.x`), scenery objects (`.sco` plus meshes and textures), vehicles (`.bus`, `model.cfg`, `passengercabin.cfg`), interiors (no format of their own, a subset of the vehicle files), and the `.o3d` and `.sco` grammars.
2. Two frames and two box conventions appear in the docs. Mesh space is left-handed, Y-up. Vehicle files use x right, y forward, z up. A scenery `[boundingbox]` is half-extents, a vehicle `[boundingbox]` is full extents. The docs label these inconsistently (gaps G1, G3).
3. Readers exist for all five kinds (`opts-omsi-binary`, `opts-omsi-scenery`, `opts-omsi-vehicles`, `opts-importer`). The editor's validation rules are a specification only, and the hot-reload check has no mesh kind (G14).
4. OMSI's runtime texture fallback is `.bmp` to `.dds` only. Recommendation: export `.dds` and keep power-of-two sizes until Q-TX04 is settled.
5. Sixteen gaps are listed in section 4. Keyed (scrambled) `.o3d` files are not content an SDK should write or decode, and the governance for them is undecided (G9).

## 1. Facts per content type

Each row: the fact, what the agent must do, and the source. "Reader" means the code that parses the kind.

### 1.1 Scenery object (folder of `.sco`, meshes, textures)

| Fact | Agent rule | Source |
| :--- | :--- | :--- |
| Meshes resolve relative to the pack's `model/` folder; textures in the pack's `texture/`, then the global `Texture/` | Put `.o3d` under `model/`, textures under `texture/` | `docs/src/formats/text/sco.md:36`; `docs/src/formats/textures.md:44-50` |
| `[mesh]` names an `.o3d`, or an `.x` for tree helpers; `[matl]` follows its `[mesh]` | One `[mesh]` block per mesh, `[matl]` lines after it | `sco.md:109-132`, `sco.md:158-170` |
| Only `[friendlyname]` is mandatory (community wiki, restated) | Always emit `[friendlyname]` and `[groups]` (count, then names) | `sco.md:605-616` |
| Collision: `[collision_mesh]` (misspellings accepted), `[nocollision]`, `[boundingbox]`, `[cog]`, `[crashmode_pole]` | Emit the canonical `[collision_mesh]`; box written as half-extents (see G3) | `sco.md:207-215`; `crates/opts-omsi-scenery/src/formats/scenery/sco/object/properties.rs:61-70` |
| Junction and road objects add `[traffic_lights_group]`, `[traffic_light]`, `[phase]`, `[path]` (12 values) | Only for junction templates; generate paths, do not hand-type them | `sco.md:324-392`, `sco.md:589-603` |
| Reader: `scenery_from_bytes` and `CheckKind::Sco` | Round-trip every exported object through `scenery_from_bytes` | `crates/opts-importer/src/scenery.rs:35-38`; `crates/opts-importer/src/check.rs:14-30` |

### 1.2 Vehicle (`.bus`, `Model/*.cfg`, meshes)

| Fact | Agent rule | Source |
| :--- | :--- | :--- |
| Layout: `<Name>.bus` (+ `.ovh` for AI), `Model/<model>.cfg`, `Model/<folder>/*.o3d`, `Texture/`, `Script/`, `Sound/` | Emit this layout from the native project | `docs/src/editor/content-vehicles.md:13-22` (file tree in §1) |
| `[model]` names the model cfg. `[mesh]` paths resolve from the config folder or `model\`, whichever resolves more meshes; 98.8 % resolve, 1.2 % under neither | Write paths relative to the config folder; check each one | `docs/src/formats/text/vehicles/model_cfg.md:104` |
| `[boundingbox]` is 12 lines: primary is width, length, height, offset x/y/z, **full extents**; secondary purpose unknown | Write full extents and fit them to the body mesh | `docs/src/formats/text/vehicles/bus.md:325-332`; `crates/opts-omsi-vehicles/src/formats/vehicles/bus.rs:159-161`; `crates/opts-omsi-vehicles/src/formats/vehicles/bus/parse/chassis.rs:37-50` |
| `[mass]` in tonnes; `[schwerpunkt]` height in metres; `achse_raddurchmesser` in metres | Use SI units throughout | `bus.md:303`, `bus.md:349` |
| Vehicle frame: x right, y forward, z up, metres (sound and passenger files) | Convert Blender Z-up to this frame in the exporter | `docs/src/formats/text/vehicles/sound_cfg.md:125`; `passengercabin_cfg.md:114-116` |
| `[matl]` gives texture and 0-based slot index; `[matl_*]` modifiers apply until the next `[matl]` | One `[matl]` per material slot of the mesh | `model_cfg.md:248-262`; validator AST-001 (`docs/src/editor/validation.md`) |
| `[newanim]`: the first declared block is innermost; the factor 57.2957… converts radians | Order wheel spin, then suspension, then steering | `model_cfg.md:208-219` |
| `[CTC]` folder must exist; `[friendlyname]` default repaint must be defined by a `.cti` | Emit the repaint folder and `.cti` with the vehicle | `validation.md` rule VEH-004; `content-vehicles.md` §5 |
| Reader: `opts-omsi-vehicles` bus and model AST; `CheckKind::Bus` and `CheckKind::ModelConfig` | Parse-check every `.bus` and `model*.cfg` | `crates/opts-importer/src/check.rs:14-30` |

### 1.3 Interior (no format page; spread over vehicle files)

| Fact | Agent rule | Source |
| :--- | :--- | :--- |
| `[viewpoint]` is a bitmask: 1 outside, 2 inside, 4 AI bus; value 3 means both sides | Mark cabin meshes `2`; AI-only cabins `6` | `model_cfg.md:132-158` |
| Open: the ego camera inside a standing bus counts as outside; the walking character's rule is unknown | Do not rely on viewpoint for character-only cabins | `model_cfg.md:154-156` (open question note) |
| `[interiorlight]` is 8 lines: variable, second value, R, G, B (0–255), x, y, z | Emit exactly 8 lines; second value name is in conflict (G12) | `model_cfg.md:127`, `model_cfg.md:360-379`; `crates/opts-omsi-vehicles/src/formats/vehicles/model/ast/light.rs:5-15` |
| `[illumination_interior]`: four light indices, `-1` means unaffected | Index into the model's interior light list, in `model.cfg` order | `model_cfg.md:113`; `passengercabin_cfg.md:135-141` |
| `[passpos]` and `[drivpos]`: x (m, right +), y (m, forward +), z (m, contact point), rot (degrees, 0 = forward) | Place seats in metres relative to the vehicle origin (scope of Q-007 is ambiguous, G13) | `passengercabin_cfg.md:110-118`, `:426` |
| `[matl_allcolor]` (15 values) is used only for LOD AI interiors and is not understood | Do not emit | `model_cfg.md:289`, Q-013 |
| Reader: `crates/opts-importer/src/cabin.rs` | Parse-check passenger cabin files | `crates/opts-importer/src/cabin.rs` |

### 1.4 `.o3d` (binary mesh)

| Fact | Agent rule | Source |
| :--- | :--- | :--- |
| Magic `84 19`, version byte; v1 has a 3-byte header and no flags; v3+ has a flags byte; v4+ has a `u32` stamp | Write v7, flags `0`, stamp `0xFFFFFFFF` (the plain marker) | `o3d.md:83-101`; `crates/opts-omsi-binary/src/formats/o3d/header.rs:11`, `:56-65` |
| Chunk order is fixed: `0x17` vertices, `0x49` faces, `0x26` materials, then optional `0x79` matrix and `0x54` bones. No length fields | Write exactly this order, no padding | `o3d.md:39-51`; `crates/opts-omsi-binary/src/formats/o3d/parse.rs:120-165` |
| Counts are `u32` in v3+ and `u16` in v1. Indices are `u16` unless flags bit 0 is set | Use v7 with `u32` counts and `u16` indices (under 65,536 vertices per mesh) | `o3d.md:103-112`; `crates/opts-omsi-binary/src/formats/o3d/index.rs:13`, `:16` |
| Vertex is 32 bytes: position, normal, UV. Position: +X right, +Y up, +Z forward, left-handed. UV origin top-left, V down | Map Blender (x, y, z) to mesh (x, z, y) and reverse winding, which keeps faces front-facing; verify in OMSI (G1, G2) | `o3d.md:114-135`; `crates/opts-omsi-binary/src/formats/o3d/vertex.rs:15` |
| Faces are counter-clockwise in mesh space; back faces are culled | Export CCW in mesh space | `o3d.md:137-152` |
| Material is 44 bytes of floats plus a length-prefixed texture name. Floats 0–3 diffuse RGBA (alpha in float 3), 4–6 specular, 7–9 emissive, 10 power. Name has no terminator, may be empty | One material per texture; ASCII names only | `o3d.md:154-173`; `crates/opts-omsi-binary/src/formats/o3d/material.rs:44-75`, `:120` |
| Matrix chunk is optional. OPTS applies only scale and translation; about 60,000 corpus files carry axis permutations | Bake transforms into vertices; write no matrix chunk (G4) | `o3d.md:175-186` |
| Bone-weight chunk: bones by name, entries of `u16` vertex and `f32` weight; repeats are de-duplicated by OPTS | Do not author skinned meshes yet (G5) | `o3d.md:188-211`; `crates/opts-omsi-binary/src/formats/o3d/chunks.rs:163-174` |
| Header stamp other than `0xFFFFFFFF` marks a keyed (protected) file. The editor treats keyed meshes as read-only | Never write or decode keyed meshes in the SDK (G8, G9) | `o3d.md:374-380`; `docs/src/editor/README.md:84` |
| Reader accepts leading junk, text-mode damage (`0x20` for `0x00`) and wrapped v1 counts. It stops at the first unknown tag after the materials, so trailing bytes pass | Validator must be stricter than the reader: exact EOF, indices below vertex count, material index below material count (G6, G7) | `crates/opts-omsi-binary/src/formats/o3d/parse.rs:26-33`, `:62-110`, `:120-165` |

### 1.5 `.sco` (scenery keyword file)

| Fact | Agent rule | Source |
| :--- | :--- | :--- |
| Encoding CP1252; a few add-ons are UTF-8 | Write ASCII only | `sco.md:88-92` |
| A keyword starts a line, is alone on it, and is bracketed. Indented keywords are comments; apostrophe starts a comment | Emit keywords flush-left, one per line | `sco.md:64-72` |
| Modifiers (`[matl*]`, `[visible]`, `[shadow]`, `[alphascale]`…) apply to the most recent `[mesh]`; before the first `[mesh]` they apply to the whole object | Emit modifiers directly after their `[mesh]` | `sco.md:109-132` |
| Each keyword takes a fixed count of lines: `[boundingbox]` 6, `[path]` 12, `[matl]` 2, `[light_enh_2]` 23 or 24 | Match the count exactly | `sco.md:158-300`; `docs/src/formats/text/sco-sli-audit.md` |
| `[matl_alpha]`: 1 and 2 dominate the corpus; meanings of 0, 3, 16 are unverified | Emit 1 or 2 only | `sco.md:158-206`; Q-SCO-001 |
| `[NightMapMode]` values 0–4 are common in the corpus; OPTS parses the mode but does not read it | Pick the mode that matches the object's purpose from the table | `sco.md:189-197` |
| Errors: `InvalidNumber`, `MissingParameter`, `InvalidFormat`, each with a line number; collected as warnings | Treat any warning as a failed export | `crates/opts-omsi-scenery/src/formats/scenery/error.rs:7-35`; `crates/opts-omsi-scenery/src/formats/scenery/sco/parse.rs:113` |
| Reader: `SceneryObject::parse` through `scenery_from_bytes` | Round-trip in tests | `crates/opts-omsi-scenery/src/formats/scenery/sco/parse.rs:40-53` |

## 2. Gaps in the docs

Each gap is one line and could become an issue.

- **G1.** Frame labels disagree. `o3d.md:124-126` says +Y up, +Z forward (left-handed). `model_cfg.md:213` calls the vehicle frame "OMSI axes (x right, y forward, z up)", and `animation-axes.md:6` calls the same OMSI frame left-handed with Y up. The scenery-object-to-mesh space relation is not stated anywhere.
- **G2.** Winding has two rules: `o3d.md:147` says CCW in mesh space, while `content-assets.md:17` says winding is reversed on import. One export rule, with a test, is missing.
- **G3.** Box conventions conflict. `sco.md:213` says the scenery box is half-extents with "same layout as in `.bus`"; `bus.md:325-332` says full extents. `crates/opts-world-load/src/traffic/graph/register.rs:62-63` doubles the scenery value (half-extents). `content-assets.md` §4 says scenery boxes "mix" conventions, which is not backed by a cited count.
- **G4.** The matrix chunk: `o3d.md:186` says OPTS applies only scale and translation. No doc says what an exporter should write, so the default is undefined.
- **G5.** Bone weights: `o3d.md` Q-010 (bone names against `model.cfg`, weight normalisation) is open.
- **G6.** The reader salvages damaged files and accepts trailing bytes, while `o3d.md` defines a strict EOF walk. No doc says what a validator must reject (`parse.rs:26-33`, `:120-165`).
- **G7.** Face material indices are stored without a range check against the material count (`parse.rs:125`). No rule in the formats docs covers it.
- **G8.** `o3d.md:90-101` calls the stamp "opaque, ignored", but `parse.rs:161` treats any stamp other than `0xFFFFFFFF` as an encryption key.
- **G9.** `o3d.md` Q-008 says analysis of keyed files "stops until the maintainer decides", while addenda 4–16 (`o3d.md:374-591`) record the decoding. The decision is not recorded in the doc set.
- **G10.** `sco.md:561` says unknown keywords produce a `WARN`, but `parse.rs:47-50` discards the handled flag and `object/properties.rs:91` returns `Ok(false)`. No warning is emitted in the parser code read.
- **G11.** Texture rules are open: Q-TX04 (non-power-of-two and mip chains), Q-TX05 (sRGB or linear), Q-TX07 (UV against image origin, rated High, tested only for `.bmp`) in `textures.md:195-198`.
- **G12.** `[interiorlight]` second value: the code calls it `range` (`light.rs:11`), `model_cfg.md:127` says range, `model_cfg.md:227` and `:377` call it a factor. Line 377 is an unfinished "needs verification" note.
- **G13.** No interior page exists. Interior facts are spread across `model_cfg.md` and `passengercabin_cfg.md` (Q-001 scope unresolved; Q-007 says both "segment-local" and "vehicle origin").
- **G14.** Validators are spec only. `docs/src/editor/validation.md` lists SCO-001, VEH-002, AST-002 and REF-005, but `crates/opts-edit/src` has no validate module. `CheckKind` (`check.rs:14-30`) has no mesh or texture kind, so `.o3d` and textures are never checked on hot reload.
- **G15.** Mesh path base rule: `model_cfg.md:104` resolves 98.8 %, and 1.2 % resolve under neither folder. No rule tells an exporter what to write for those.
- **G16.** Metadata drift: `sco.md` says "Last Updated 2026-10-07" while citing 2026-11-29 and 2026-11-16 counts. `o3d.md` says 2026-10-05 while citing 2026-10-18 addenda.

## 3. Clean-room constraints per format

- **`.o3d`.** Black-box observation and reading public or GPL code for education are permitted (ADR-0002 §1). `o3d.md:376` says the Blender add-on was read "for structure only". ADR-0002 §4 forbids copying or paraphrasing its code, and this report does not reproduce any constant or rule from the scrambler addenda. The SDK must not ship a decoder for keyed meshes, and must not write keyed meshes (`editor/README.md:84`).
- **`.sco`, `.bus`, `model.cfg`, `passengercabin.cfg`.** These are text grammars. The community-wiki facts are restated, not copied (`sco.md:605-616`, CC BY-SA). Embedded tutorial text in OMSI `.sco` files must not be copied into the SDK.
- **`.osc` scripts and variable lists.** Hash-only in the installation. Never paste script text into the SDK (CLAUDE.md §8; `content-assets.md` §5).
- **Textures and meshes as assets.** Do not ship OMSI `.dds`, `.o3d` or `.sco` files with the SDK (ADR-0002 "Asset Distribution").
- **`.x`.** A public DirectX format. OMSI-specific behaviour comes only from `docs/src/formats/binary/x.md`.

## 4. What I could not verify

- Every `[M]` and `[M: Tnn]` claim (T01–T07 in `o3d.md`, T204–T205 in `textures.md`) depends on in-game tests in an OMSI install. I could not run or repeat them.
- Whether OMSI loads salvaged, trailing-byte or wrapped-count files. The reader accepts them; OMSI's behaviour is not known.
- Whether OMSI emits a warning for an unknown `.sco` keyword (G10 is from parser code only).
- Which texture fallback OMSI runs beyond `.bmp` to `.dds`, and whether it sniffs content (`textures.md` Q-TX02).
- The corpus counts (165,750 `.o3d`, 49,762 `.sco`, and others) are quoted from the docs. I did not re-count them.
- The scrambler addenda; I did not open `docs/src/meta/scramble-chain-2026-10-16.md`.
- Runtime frame and winding of an exported mesh: this needs a test file loaded in OMSI.
- No tests or builds were run, per the task rules.

## 5. Sources

- `docs/src/formats/binary/o3d.md`, `docs/src/formats/binary/o3d-chunks.md`, `docs/src/formats/binary/x.md`
- `docs/src/formats/text/sco.md`, `docs/src/formats/text/sco-sli-audit.md`, `docs/src/formats/text/scenery-scripts.md`
- `docs/src/formats/text/vehicles/bus.md`, , `docs/src/formats/text/vehicles/passengercabin_cfg.md`, `docs/src/formats/text/vehicles/sound_cfg.md`, `docs/src/formats/text/vehicles/hof.md`
- `docs/src/formats/textures.md`, `docs/src/formats/gap-analysis.md`
- `docs/src/architecture/animation-axes.md`
- `docs/src/editor/content-assets.md`, `docs/src/editor/content-vehicles.md`, `docs/src/editor/validation.md`, `docs/src/editor/README.md`
- `docs/src/adr/0002-clean-room-policy.md`
- `crates/opts-omsi-binary/src/formats/o3d/{header,parse,index,vertex,material,chunks}.rs`
- `crates/opts-omsi-scenery/src/formats/scenery/sco/{parse,object,data}.rs`, `crates/opts-omsi-scenery/src/formats/scenery/sco/object/properties.rs`, `crates/opts-omsi-scenery/src/formats/scenery/error.rs`
- `crates/opts-omsi-vehicles/src/formats/vehicles/bus.rs`, `crates/opts-omsi-vehicles/src/formats/vehicles/bus/parse/chassis.rs`, `crates/opts-omsi-vehicles/src/formats/vehicles/model/ast/light.rs`
- `crates/opts-importer/src/check.rs`, `crates/opts-importer/src/scenery.rs`, `crates/opts-importer/src/cabin.rs`
- `crates/opts-world-load/src/traffic/graph/register.rs`
- `crates/opts-bevy/src/model/texture_load.rs`, `crates/opts-bevy/src/mesh.rs`
