# Glass AO classification, its interplay, and glass in scenery (OPTS-133, OPTS-134, OPTS-143)

| Metadata | Value |
| :--- | :--- |
| **Tickets** | [OPTS-133](../../planning/issues/tasks/OPTS-133-glass-ao-classification.md), [OPTS-134](../../planning/issues/tasks/OPTS-134-glass-ao-interplay.md), [OPTS-143](../../planning/issues/tasks/OPTS-143-glass-visual-scenery.md) |
| **Date** | 2026-12-31 |
| **Scope** | Code read at this branch (`agent/res-glass`, base `bc1d05c2`). No cargo build, no test run, no game run. Earlier desk notes: [iss133](iss133-2026-12-24.md), [iss134](iss134-2026-12-24.md), [iss143](iss143-2026-12-24.md). Line numbers re-checked today. |

## Summary table

| Question | Verdict | Next step |
| :--- | :--- | :--- |
| Q1 (OPTS-133): is there a pure "gets the override" function reading only the registry kind? | No. The decision is spread over `note_surface` (registry), `is_runtime_edited` and `glass_copy_of`. The "override" is in practice "has a glass copy". Proven. | Option A below: extract `wants_glass_copy(kind, runtime_edited, has_store)` and test it. Owner picks A or B. |
| Q2 (OPTS-133): do plain, mirror and water never get it, with tests? | Mirror and plain: correct by code (proven), no test through the loader path. Water: not registered (proven for the spline path, `glass_materials: None`); no test. | Synthetic tests in section 4. |
| Q3 (OPTS-134): is the override independent of the AO setting? | Yes by layering (proven: the copy path cannot see the mode). But the switch `ao_ignore` is hard-wired on and nothing turns it off (proven). So "with and without the override" cannot be compared in the game without a code switch. | Add a test-only or debug switch, or accept that only the AO setting is toggled. |
| Q4 (OPTS-134): does `msaa4` leave the picture unchanged? | Likely by code (no SSAO, so no prepass, so N equals Bevy's default), but the copy still uses the extended pipeline. Not proven; byte claim has no test and OPTS-135 has no byte step. | Owner decides whether "byte-identical" is required (section 6). |
| Q5 (OPTS-143): glass in scenery, copy path and light maps | Store threaded (proven). Light maps on scenery glass are handled by a separate query (proven). Whether a scenery glass pane gets a copy depends on its blend state and binding, which were not traced per object. | Map check, section 6. |
| Which cases does the classifier get wrong? | Section 3: 9 cases, most need the corpus to count. | Corpus count (names and alpha modes) from the installed game, read-only. |

## 1. Trace of the current code (file:line)

**1a. Name test.** `crates/opts-bevy/src/glass/names.rs:8-21` `is_glass_name`: substring match on `glas`, `glass`, `scheibe`, `fenster`, `window`, `verglas`, `windscreen`, `windshield`. Case-folded by the caller.

**1b. Classification.** `glass/names.rs:53-63` `classify(texture, blended)`:
- folder part stripped (`:55`);
- `reflexion<N>` is `Mirror` whatever the blend (`:56-57`);
- otherwise `Glass` only when `blended && is_glass_name(stem)` (`:58-59`);
- else `None`.

**1c. Registration.** `glass/registry.rs:22-39` `note_surface(handle, texture, material, force_glass)`:
- `blended = alpha_mode == Blend` (`:28`);
- `force_glass && blended` gives `Glass` without a name test (`:29-30`); otherwise `classify(texture)` (`:32`);
- the mirror index is taken from the name (`:35-37`);
- `insert` (`:41-65`) uses `or_insert` (`:50`): the **first** registration of a handle id wins, later calls are ignored.

**1d. Call sites in the loader.**
- `model/o3d_loading/part_builder/assemble.rs:67` calls `note_part_material` for every slot, which calls `note_surface(.., false)` at `:93-94`. The name used is `res.tex_name` (`:83`, `texture_and_material.rs:24-27`): the slot override's texture if set, else `primary_texture()` = the **first** texture of the material (`opts-omsi-binary/src/formats/o3d/material.rs:32-33`).
- Transmap glass pass: `assemble.rs:110-121` builds `glass_part` and calls `note_surface(.., true)` at `:118`. The base body is set to `Mask(TRANSMAP_OPAQUE)` at `materials.rs:91` before it is noted, so the body is not blended and not glass.
- Body glass split (alpha 2, no trans map): `texture_and_material/glass.rs:12-16` makes `glass_tex`; it then goes through the same forced glass pass.

**1e. Blend state (the input to `classify`).**
- `material.rs:93-97`: `alpha < 0.99` gives `Blend`, else `Opaque`; `effective_diffuse_alpha` (`material.rs:48-54`) reads diffuse alpha < 0.01 as 1.0.
- `materials.rs:58-62`: an `[matl_alpha]` override of mode 2 gives `Blend`; other non-zero modes give `Mask(0.5)`.
- `materials.rs:68-70`: `blended_by_map` gives `Blend` only when there is no alpha override.
- `material.rs:133-135` `uses_texture_alpha`: mode 0 or none means the texture alpha is ignored.
- So: a named window is glass only if its material blends. A named window with `[matl_alpha] 0` or `1` is not glass, even when its texture has real transparent parts.

**1f. The copy decision.** `model/o3d_loading/part_builder/glass_copy.rs:19-43` `glass_copy_of`:
- returns `None` if `is_runtime_edited` (`:24`: alpha variable, free texture or rendered text, `:49-51`) or if the registry kind is not `Glass` (`:25-26`);
- otherwise pools one copy per base id (`:29`, `glass/ext.rs:90-101`) and calls `register_extension` (`:40`);
- no store (`glass_materials: None`) gives `None` (`:31`).
- A light-mapped part is not runtime-edited (`:105` test), so it gets a copy; its light is driven by `glass_light_map_system` (`vehicle_lights/light_map.rs:60-93`).

**1g. Shader switch.** `glass/ext.rs:41-49` `Default` sets `ao_ignore.x = 1.0`. Nothing in `crates/` sets it to 0 (grep: only the default and one test, `ext.rs:123`). The shader `shaders/glass_ao.wesl:25-28` sets both occlusion terms to 1 when `> 0.5`. `:24` sets `N = normalize(world_normal)` always (the OPTS-136 normal fix).

**1h. Routing.** `model.rs:119-124` `attach_model_parts` binds `GlassMaterial` when `glass_ext` is set. The doc at `glass/ext.rs:9-11` ("routing ... is not done here") is **stale**: routing exists. Defect under CLAUDE.md section 10; fix in the same change as any code change.

**1i. Runtime systems that query standard materials on entities.** A copy entity has `MeshMaterial3d<GlassMaterial>` and no `MeshMaterial3d<StandardMaterial>`. Systems that query only the standard component skip copies:
- `scenery_runtime/alpha.rs:44`, `vehicle_lights/alpha.rs:22`, `free_texture.rs:69`: these parts are excluded at copy time (alpha or free texture), so no loss (proven by 1f).
- `vehicle_lights/light_map.rs:27` and `scenery_runtime/effects.rs:160-172`: both have a glass branch (`glass_light_map_system`, `glass_light_maps`), so no loss (proven).
- `mirrors/*`, `tree_wind/*`: mirror panes are `Mirror`, never copies, so no loss. Trees are built with `glass_materials: None` (`opts-world-load/src/trees.rs:55`).
- Not checked: wetness and tyre passes (`reflections::note_material`, `assemble.rs:98`) act on handles in their own registry; whether they reach a glass copy was not traced.

**1j. Sync.** `glass/sync.rs:37-41` only touches `Glass` entries; `:63-70` applies the same look to the copy through `entry.extension`. Copies therefore follow `glass_reflections`.

**1k. Tests that exist.** `glass/tests/setting.rs:5-23` (`names_are_classified`): names and opaque windows, mirror names, housings. `glass/tests/setting.rs:25-59`: the look follows the setting. `glass/ext.rs:122-...`: shader source checks and the pool. `glass_copy.rs:53-111`: `is_runtime_edited` only. `transmap_split_tests.rs`: the split arithmetic only. **No test** covers `note_surface` with `force_glass`, `glass_copy_of`, the water path, or the loader classification of a whole material.

## 2. Water and mirror, the two exclusions (OPTS-133 Story 2.2)

- Mirror: `classify` returns `Mirror` before the blend test (`names.rs:56-57`), so `glass_copy_of` returns `None` (`glass_copy.rs:25`). **Proven by code.** No test through `glass_copy_of`.
- Water: the water splines are built with `glass_materials: None` (`opts-world-load/src/tile_ground/water_splines/splines.rs:32`), so no copy is possible there. Water materials do go through `note_part_material` only if they are built by the model loader, which the spline path does not use. **Likely, not proven**: no water texture name was checked against `is_glass_name` (the corpus is outside the repo).
- Plain opaque material: not blended, so `None` (`names.rs:58`). **Proven by code.**

## 3. The cases the classifier can get wrong

| # | Case | Result today | Where | Verdict |
| :-- | :--- | :--- | :--- | :--- |
| C1 | Window texture with `[matl_alpha] 0` (opaque) but real transparent holes | Not glass, no copy, keeps the SSAO speckle | `material.rs:133`, `materials.rs:68-70` | Intended by the names test ("opaque is not glass"), but may miss real windows. Count needed. |
| C2 | Window with `[matl_alpha] 1` (mask) | `Mask(0.5)` from `materials.rs:58-62`, not blended, not glass | `materials.rs:58-62` | Probably wrong for cut-out windows. Count needed. |
| C3 | Window with `[matl_alpha] 2` and a trans map, and an alpha override of 1 | `split` false, `blended_by_map` but Mask, so not glass | `texture_and_material.rs:64-99`, `materials.rs:68` | Probably a gap. Count needed. |
| C4 | Frame or wiper texture containing a glass word, blended (`fensterrahmen`, `Scheibenwischer`, `scheibenheizung`) | Gets glass look and a copy | `names.rs:8-21` | False positive; OPTS-138 saw `Dialogfenster` and `scheibenheizung` and called them harmless. Blend state decides. |
| C5 | Name only on a non-first texture (window in second texture of a multi-texture material) | `primary_texture()` only, so `None` | `material.rs:32-33`, `texture_and_material.rs:27` | Likely miss. Count needed. |
| C6 | Glass in transmap pass with a mirror-like name | Forced glass (`names.rs` not consulted, `registry.rs:29`) | `registry.rs:29-30` | Intended. |
| C7 | Opaque texture with diffuse alpha < 0.99 named `fenster` | Blend, so glass | `material.rs:93` | Intended, but diffuse alpha is a tint, not coverage. Open. |
| C8 | Same pooled handle for two names (same content and image) | First name wins (`registry.rs:50`) | `registry.rs:50`, `instancing pool keys.rs:43` | Low likelihood; no evidence. |
| C9 | Missing texture (sentinel material) | The sentinel replaces the material before it is noted (`assemble.rs:53-55`, `:67`), so a missing window is noted as the sentinel's kind, not glass | `assemble.rs:53-55`, `:67` | Intended; line numbers not re-checked. |
| C10 | Names with `glas` inside unrelated words (`glasur`, `Glaskoerper`) | Only matters if blended | `names.rs:10` | Low. |

The transmap glass pass is built only when the split applies (`texture_and_material.rs:64-99`, `split` at its line 74 area), so an unsplit window never reaches the forced path.

## 4. Proposed approach and synthetic tests (OPTS-133, OPTS-134)

**Approach A (recommended).** Add a pure function in `glass/ext.rs` (the copy decision belongs there, not `look.rs`, which is about the look):

```
pub fn wants_glass_copy(kind: Option<SurfaceKind>, runtime_edited: bool, has_store: bool) -> bool
```

`glass_copy_of` calls it (`glass_copy.rs:24-28`). Its inputs are the three things the decision reads. Story 2.1 then holds: the decision depends on the registry kind and run-time bindings only, and the store test is separate. Note the story says "read only the registry kind"; the run-time binding is also read, so the story text needs changing (option B) or the function needs the extra input (option A). This is the owner's decision.

**Synthetic tests (no GPU, no registry needed for the pure function):**
1. `wants_glass_copy(Some(Glass), false, true) == true`.
2. Table over `{None, Some(Glass), Some(Mirror)} x {false,true} x {false,true}`: true only for `(Glass, false, true)`.
3. `classify("Fenster.tga", true) == Glass`, `classify("reflexion0.bmp", true) == Mirror`, `classify("karosserie.bmp", true) == None` (already partly in `setting.rs:5-23`).
4. Water: name `wasser.dds` blended gives `None`; a copy is impossible without a store (`has_store=false`).
5. Plain opaque `fenster.tga` (not blended) gives `None` (already in `setting.rs:8`).
6. Registry: `note_surface(h, Some("fenster.tga"), &blended, false)` then `note_surface(h, Some("karosserie.bmp"), &blended, false)`: the first kind is kept (`registry.rs:50`). Assert it, so a future change is deliberate.
7. `note_surface(h, Some("reflexion0.bmp"), &opaque, true)`: force glass needs a blended material, so it falls back to `classify` and gives `Mirror` (`registry.rs:29-32`). Assert it.

**Fail-first proof (CLAUDE.md section 4):** a bug fix needs a test that fails on the parent commit. For Approach A the "bug" is the untested decision; the test fails to compile before the function exists. For C1-C3 no fix is proposed here; they need counts first.

**Interplay test (OPTS-134, Story 3.1 box 2):** a pure check that `wants_glass_copy` does not read AO: the function has no AO input (type-level proof), so a test is redundant. Write the sentence in the issue and point to the crate layering (option B in the desk note). For Story 3.2 (`msaa4`), no synthetic test can prove a picture; a game capture is needed.

## 5. OPTS-143 scenery facade

- The store reaches scenery and tile models (`tile/meshes.rs:62`, `OPTS-140` Story 4.1). Proven.
- Scenery glass copies follow the same `glass_copy_of` rule (`glass_copy.rs:19-28`). Proven by reading; the per-object binding (`needs_runtime`, `scenery_runtime/spawn.rs:44-58`) was not traced.
- Scenery light maps on glass have a separate query (`scenery_runtime/effects.rs:160-172`). Proven.
- Scenery alpha parts are excluded from copies (`glass_copy.rs:50`). Proven.
- Which facade to use, and whether any window there is blended (C1-C3), is open. Needs the game.

## 6. What only eyes on a real map can settle

1. Whether real windows on the bus route are blended (`[matl_alpha] 2`) or opaque/mask (C1, C2): the classifier's main blind spot. A read-only count of the installed `.o3d` material records would answer it without the game; that needs the owner's approval for reading installed game data.
2. Whether C4 false positives (frames, wipers, dialogs) look wrong on screen when they get the glass look.
3. Whether `msaa4` is visually identical (OPTS-134 Story 3.2), and whether the owner wants a byte claim or "no visible change".
4. Whether the AO-on speckle at a real facade is gone with the copy (OPTS-136 measured cabin only). For a facade, the expected sign: with AO on the copy and the standard material should differ; with AO off they should match except for normal maps. A mismatch with AO off would mean a bug in the copy, not in the override.
5. Whether wetness/tyre passes touch glass copies (section 1i, not traced).

## 7. Novel solutions

Searches run on 2026-12-31 (links below). Nothing found that matches our exact setup (Bevy `ExtendedMaterial` copy with a fixed override and a name-based classifier).

**N1. Classify by coverage, not by name.** Instead of a name list, derive glass from the texture's alpha coverage and the transmap split (the split already computes an opaque share, `transmap_split_tests.rs:35`). What is new: the classifier would read the pixels the loader already decodes, so C4 and C5 go away and C1-C3 are covered. How: `compose_alpha`/`transmap_glass` already compute the glass layer; a "glass fraction" per texture would replace `is_glass_name`. Nearest prior work: multilayer AO for transparent surfaces, which uses opacity per layer, not classification ([TU Delft repository, multilayer AO](https://repository.tudelft.nl/file/File_d46e1579-2d83-46c4-9261-c3daaa0ad832); [CAD Graphics 2013, MultilayerAO](https://animation.rwth-aachen.de/media/papers/2013-CADGraphics-MultilayerAO.pdf)). Risk: a pale frame has coverage too. Smallest experiment: on the corpus textures, compare the coverage rule with the name rule (read-only, no game); report the disagreements.

**N2. Keep the occlusion exclusion in the prepass, not in the shader.** Today the override is a shader patch on the pane and needs a copy per material. A prepass-side alternative: write "no occlusion" for blended panes into the normal prepass so SSAO reads as unoccluded at that pixel, which would remove the copy entirely for AO. What is new here is the copy is not needed; the risk is that the prepass is shared with opaque geometry, and writing alpha into the normal prepass would need Bevy support. Searched: [Bevy SSAO example source](https://www.github.com/bevyengine/bevy/blob/main/examples/3d/ssao.rs), [bevy ssao.rs 0.17.3](https://docs.rs/bevy/0.17.3/src/ssao/ssao.rs.html). Nearest: McGuire's transparency work keeps opaque rendering separate and does not modify opaque surfaces ([NVIDIA 2017, phenomenological transparency](https://research.nvidia.com/sites/default/files/pubs/2017-03_Phenomenological-Transparency/McGuire2017Transparency.pdf)). Smallest experiment: a headless check of whether the SSAO shader reads the normal prepass alpha channel in this Bevy version (read the source, no build).

**N3. Turn the override into per-material data, not a copy.** One material with a per-instance uniform instead of a second asset. What is new is that it removes the copy pool (OPTS-137) and the sync duplication (`sync.rs:63-70`); the risk is the instancing path. Nearest prior art: standard per-material parameters in Three.js SSAO (no exclusion, only `alphaTest` workarounds: [soft8soft topic](https://www.soft8soft.com/topic/transparent-material-cancels-ao-and-other-transparent-objects/)). Smallest experiment: none on the game; a read of whether `ExtendedMaterial` bindings can differ per entity.

Prior work for N1 (a loader-side classifier by alpha coverage) was **not searched**: the two searches concerned ambient occlusion on transparent surfaces (corrected 2026-12-31).

Sources: [McGuire 2012 SAO](https://research.nvidia.com/sites/default/files/pubs/2012-06_Scalable-Ambient-Obscurance/McGuire12SAO.pdf), [Wikipedia SSAO](https://en.wikipedia.org/wiki/Screen_space_ambient_occlusion), [Three.js SSAOPass forum](https://discourse.threejs.org/t/ssaopass-and-transparent-background/56724).

## 8. Not verified

- No build, no test run: every "proven" claim is from reading.
- Water texture names and the corpus blend counts (C1-C5) need the installed game data.
- Whether Bevy's SSAO reads any prepass alpha channel (N2): not checked in source.
- Wetness and tyre passes on glass copies (1i): not traced.
- The line numbers in section 1 are from this worktree at `bc1d05c2`.
