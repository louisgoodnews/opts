# OPTS-070 and OPTS-071: height service, normals, water, Rheinhausen, tile streaming threads: research

| Field | Value |
| :--- | :--- |
| **Issue(s)** | [OPTS-070](../../planning/issues/tasks/OPTS-070-tile-streaming-async-jobs.md), [OPTS-071](../../planning/issues/bugs/OPTS-071-terrain-height-service-and-water.md) |
| **Cards** | [M-0024](../../src/roadmap/phase-4/M-0024.md), [M-0025](../../src/roadmap/phase-4/M-0025.md), [M-0053](../../src/roadmap/phase-4/M-0053.md), [M-0186](../../src/roadmap/phase-20/M-0186.md), [M-0190](../../src/roadmap/phase-20/M-0190.md), [M-0089](../../src/roadmap/phase-4/M-0089.md) |
| **Date** | 2026-12-23 |
| **Base commit** | `99709fa0` |
| **Scope** | Desk research: repository and public sources. No build, no game run, no OMSI installation. |
| **Status** | Research; proposals need the owner's decision |

Line numbers are of the worktree at `99709fa0`, opened for this note. Tags: [K] code fact, 🌐 public literature, 📚 community fact, ❓ unverified. Source IDs (S1 to S5) are in the Sources table.

## 1. Summary

| Question | Answer | Confidence | Evidence section |
| :--- | :--- | :--- | :--- |
| OPTS-071.1: how many height sources, and which should be the single service | Three query paths over two stores: `GroundElevationQuery` (terrain only), `GroundIndex::height_at` (terrain plus roads, plates and bridges), and `TileTerrain::height` used directly by the tile build. The issue's "two sources" is stale: `GroundIndex` already owns a `GroundElevationQuery`. Proposed single service: `GroundIndex`, with its terrain layer shared, not copied. | high (code), medium (proposal) | §2 |
| OPTS-071.2: how are normals computed, and are borders shared? | Normals are central differences over the grid (`opts-terrain-core/src/normals.rs`). Border normals are stitched when the second tile of a pair is built (`tile_ground/border_normals.rs:41-57`). Border heights are shared in about 74 to 91 % of pairs; the rest step by up to 13.7 m (`terrain-rendering.md` §1). Final state does not depend on build order; the transient state does. | high | §3 |
| OPTS-071.3: is there a wave surface? | Yes, since commits `d5b24fbf` and `5b7d039e`: two sine trains of 6 cm and 4 cm, scaled by depth (`water/waves.rs`). The docs and the issue are stale. Vertex displacement on a 5 to 6.5 m grid is under-sampled for the 6.5 m wavelength. Recommendation: fragment-shader or normal-map waves, no vertex displacement at this resolution. | medium (code read, not seen in a run) | §4 |
| OPTS-071.4: Rheinhausen floating object | Not reproduced; cause unknown. Audit F-007 has no camera position. Two audit probes ruled out terrain triangulation and absolute-height bridges. A 2026-10-17 height-reference rule (crossings with `[splinehelper]` are absolute) is implemented in code and may explain it; that is an inference, not verified. Needs the entry point "Juliansberg" and one camera position, then a screenshot compared with OMSI. | high (status), low (cause) | §5 |
| OPTS-070: what runs off the frame thread today? | Only the file read and parse of a tile's base `.map` file, for the first two queued tiles (`tile/streaming.rs:19-34`, `map_stream/coordinator.rs:118-123`, `map_stream/parse.rs:27-31`). Everything else of a tile load runs on the frame thread, in steps of the budgeted build. Other threads exist (entry-point resolver, mip-cache prune, control server) and are not on the tile path. | high | §6.1 |
| OPTS-070: do the measurements support doing more? | For driving: no. Step 2 (M-0089, Spandau, one flight) gives a worst frame of 36.9 ms and zero frames above 50 ms. For the loading screen: the cost is cold model and texture loads, not the tile parse (parse is 1.3 % of a build). The async prefetch was delivered without a measured frame-time effect (M-0024). | medium (one map, one machine) | §6.3 |
| OPTS-070: can the "Done when" measurement clause be met? | Literally, yes: M-0089 records a measurement. But it covers one dense map, no traffic (Q-SP03 open), no repetitions, and not the prefetch that the issue's first clause is about. Later docs (M-0186, perf audit 2026-12-11) still cite 40 to 80 ms spawn spikes from an older Bad Hügelsdorf profile. Verdict: partly met; the owner should decide whether Spandau-only evidence is enough. | medium | §6.5 |

## 2. OPTS-071 item 1: ground height sources

### 2.1 Inventory at this commit

| Source | Where | Users (non-test) | Interpolation rule | What it includes |
| :--- | :--- | :--- | :--- | :--- |
| `TileTerrain::height` / `terrain_height` | `crates/opts-terrain-core/src/tile.rs:40-45`, `:53-71` | tile build: `tile_build/steps/objects.rs:39`, `tile_build/steps/surfaces.rs:84` (attachments), `:101`, `:104`, `:108` (pedestrian, rail and traffic lanes); `GroundIndex::terrain_at` | Two-triangle cell split (diagonal `b`-`c`), clamped to the grid; the `TileTerrain.cut` strip is used first when present (`tile.rs:41-44`) | Carved terrain of one tile, plus aligned spline strips when present |
| `GroundElevationQuery` | `crates/opts-terrain-core/src/query.rs:21`, `:82-85` (`height_at`), `:91-98` (`normal_at`); re-exported at `crates/opts-bevy/src/terrain_query.rs:4` and `crates/opts-bevy/src/reexports.rs:79` | held inside `GroundIndex` (`crates/opts-ground-height/src/ground_height/index.rs:21`, `:64`); inserted and removed at `insert.rs:39`, `:113` | Delegates to `TileTerrain::height` of the tile holding the point; `None` outside resident tiles | Terrain only: no roads, plates or objects |
| `GroundIndex::terrain_at` | `crates/opts-ground-height/src/ground_height/query.rs:45-47` | game and world-load (below) | Calls `GroundElevationQuery::height_at` | Terrain only |
| `GroundIndex::height_at(x, y, near_z)` | `crates/opts-ground-height/src/ground_height/query.rs:62-118` | game ground follow (`ground_follow/sample.rs:34`), `opts-world-load/src/collision/player/contact.rs:80-81` | Road samples in the 3×3 cells within half width + half a step; the sample closest to `near_z` wins; nearby samples blended with weight `1/(d+0.5)^3` (`query.rs:110`); plates (`[surface]`) as layers; terrain used when a layer is far above (`DECK_GAP_M` = 1.0, `ground_height.rs:19`) or below (`TERRAIN_LAYER_MARGIN_M` = 0.3, `ground_height.rs:17`) | Terrain, spline road surfaces, `[surface]` plates. Not object meshes |
| `GroundIndex::road_height_at` | `query.rs:52-56` | `tile/placement.rs:77` (parked cars, markings; per-tile copy) | Height only if the point is on a road and differs from terrain | Roads and plates only |
| `GroundIndex::unevenness_at` | `query.rs:9-41` | `crates/opts-game/src/in_game/omsi_world/ground_follow/wheels.rs:36-47` | Fine texture unevenness (±2 cm, M-0146) | Road texture |
| `sample_consist_ground` (sampler) | `crates/opts-game/src/in_game/omsi_world/ground_follow/sample.rs:11-40` | articulated vehicles, once per fixed step | Calls `GroundIndex::height_at` at four probe points | Same as `height_at`. Marked TEMPORARY (Q-ART-09) at `sample.rs:11-12` |
| `follow_ground` | `crates/opts-game/src/in_game/omsi_world/ground_follow.rs:52` | player vehicle | `height_at` via `wheels.rs` | Same as `height_at` |
| `control_terrain` | `crates/opts-game/src/control_terrain.rs:58` | road grade along the heading | `GroundIndex` lookup | Same as `height_at` |
| weather | `crates/opts-game/src/in_game/weather/fog.rs:59`; `weather/puddles/spawn.rs:49`, `update.rs:18` | fog and puddle placement | `GroundIndex` lookup | Roads and terrain |
| world-load collision and ground | `crates/opts-world-load/src/collision/player.rs:64`, `collision/register.rs:79`, `road_surf_load.rs:108`, `pedestrians/systems.rs:20` | player collision, pedestrians | `GroundIndex` resource | As above |
| `ground_height::register` / `unregister` | `crates/opts-world-load/src/ground_height.rs:16-40` | tile build and streamer | queue `insert_tile` / `remove_tile` on the resident index | Terrain (carved), roads, plates |

`opts-world-load/src/ground_height.rs:13` re-exports `GroundIndex` through `opts-game-state`, which re-exports `opts_ground_height::ground_height` (`crates/opts-game-state/src/in_game/omsi_world/mod.rs:7`). The game's index is therefore the `opts-ground-height` type, not a game-side copy.

### 2.2 What the issue and docs say that is stale

| Claim | Where | Status at 99709fa0 |
| :--- | :--- | :--- |
| `GroundElevationQuery` (`opts-bevy`) is used only by `terrain_query.rs` and its test | OPTS-071 Evidence | Stale. The type moved to `opts-terrain-core/src/query.rs:21`; `GroundIndex` holds it (`index.rs:21`) and every game height read goes through it. M-0025 notes this (2026-11-30 status). |
| "the game samples its own `GroundIndex`" | OPTS-071 Problem 1 | Half true: the game reads `GroundIndex`, which wraps the query. The real gap is the road and plate layer, which the query lacks. |
| "9 files under `opts-game/src` still use `GroundIndex`" | OPTS-071 Evidence | Recount: 10 files (`control_terrain.rs`, `ground_follow.rs`, `ground_follow/sample.rs`, `ground_follow/wheels.rs`, `omsi_world/mod.rs`, `resources.rs`, `weather/fog.rs`, `weather/puddles/spawn.rs`, `weather/puddles/update.rs`, and `weather/puddles.rs`, which names it in docs only). |
| "the game still uses its own `GroundIndex`" | M-0025 line 52 | Stale in the sense of "own copy": the index is shared with world-load. |
| `docs/src/architecture/terrain-rendering.md` §5 names `opts-game::ground_height` | terrain-rendering §5 | Stale path. The code is `opts-ground-height/src/ground_height/query.rs`. |
| "one copy of the terrain" is the open point (per-tile clone) | terrain-rendering §5; M-0025 line 58 | Still true, but there are two clones per tile build: one into the per-tile index (`tile_build/steps/surfaces.rs:41-45`) and one into the resident index (`surfaces.rs:51-58`). Each grid is 3,721 `f32` (about 15 KB, `tiles.md` `.map.terrain` table), so the cost is memory, not frame time. |

### 2.3 Recommendation (proposed)

Make `GroundIndex::height_at` the single service, because it is the only one that answers what a vehicle stands on (roads, plates, bridges). Keep `GroundElevationQuery` as its terrain layer, which is already the case. Then:

1. Replace the per-tile clone (`surfaces.rs:41`) with a lookup into the resident index, so `placement.rs:77` and the other per-tile users read the same data. The terrain-rendering doc already names this target (§5).
2. Remove the TEMPORARY sampler (`sample.rs:11-12`) by making `sample_consist_ground` the only articulation path. The issue's "temporary sampler named in M-0053" is this one.
3. The "same height from both paths" test exists in `crates/opts-ground-height/tests/height_service.rs`. M-0025 reports 4 passed on 2026-11-30. This note did not run it; re-run it under the owner's gate before the path is removed.

## 3. OPTS-071 item 2: normals at tile borders

### 3.1 How normals are computed now

- Grid normal: `field_normals` takes central differences along the two axes. At a grid edge it uses the neighbour's column or row; otherwise a one-sided difference (`crates/opts-terrain-core/src/normals.rs:64-99`, slope at `:102-108`). Bevy `z` runs south, so the north slope has the opposite sign (`normals.rs:93-95`).
- Neighbour data: `TileBeyond::from_neighbours` takes the neighbour's column next to the shared edge (`normals.rs:30-58`). A neighbour with another grid size counts as not held (`:48`).
- Applied to the mesh: `apply_field_normals` (`crates/opts-bevy/src/terrain/normals.rs:10-23`).
- Stitching: `beyond_of` (`crates/opts-world-load/src/tile_ground/border_normals.rs:30-37`) and `stitch_built_tile` (`border_normals.rs:41-57`) recompute a built neighbour's border normals when a tile is built. The record stores the carved grid (`crates/opts-world-load/src/tile_ground/terrain.rs:137-141`), so normals match the drawn surface. Called at `terrain.rs:143`.
- Query normal: `GroundElevationQuery::normal_at` uses central differences across tile borders when the neighbour is held (`crates/opts-terrain-core/src/query.rs:91-98`).

### 3.2 Do adjoining tiles share border height samples?

- Format: the `.map.terrain` file is 61×61 `f32` heights, row-major with `x` fastest (`docs/src/formats/map/tiles.md`, `.map.terrain` table; 14,888 bytes).
- Shared borders: `terrain-rendering.md` §1 measures that the east column of a tile equals the west column of its east neighbour within 1 cm for 74 % (Wuppertal2) to 91 % (Palma) of adjacent pairs (Aachen 79 %). The other pairs step by up to 4.6 m, 7 m and 13.7 m.
- **Conflict in the docs.** `tiles.md` line 453 says "its edge heights match between neighbours at any pitch"; `terrain-rendering.md` §8 says "Heights are not stitched: 9 to 26 % of the shared border rows differ". §8 is the later statement. The steps are treated as authored content, not a mesh error. Only the normals are stitched.
- Normal measurement (`terrain-rendering.md` §2): Aachen Linie 33, 112 tiles; median normal difference 0.20° before stitching, 95 % under 4.8°, at most 25.4°, over 5,247 east-border vertices with agreeing heights.

### 3.3 The standard fix and its load-order dependency

The standard fix for a seam from per-tile normals is the central difference across the edge, using the neighbour's first interior column (or row). The repository does this (`normals.rs:30-58`, `:64-99`).

Load-order dependency:

| Case | Result | Evidence |
| :--- | :--- | :--- |
| Tile A built, B not yet | A's east edge is one-sided | `normals.rs:81-88` falls back when `beyond` is `None` |
| B built after A | `stitch_built_tile` recomputes A's border with B's column and B's border with A's column | `border_normals.rs:41-57` |
| Both built, any order | Same final normals on both sides | Inference from the code: whichever tile is second recomputes both sides |
| A evicted | B keeps the normals stitched from A: stale but consistent, since the geometry is static | `reload/bookkeeping.rs:22`, comment at `:19` |
| Reload of A | Its record is replaced; B is recomputed on the next stitch | `border_normals.rs:47` |

The dependency is on the transient state only. A screenshot of a seam while a border is still streaming would differ from one taken after both tiles are built.

Caveat (inference, not measured): the beyond values use the carved grid, while the cut strips (`TerrainCut`, `tile.rs:41-44`) can move heights. Normals in the strip area come from the grid, not from the strip.

### 3.4 Open

- Q-TR-01 (is the seam visible?) needs a screenshot of a sloped border, after both tiles are built and during streaming. No game run was done here.
- The existing test `crates/opts-bevy/tests/terrain_normals.rs` (`the_two_tiles_of_a_border_agree_on_its_normals_once_stitched`) covers the agreement. Not run here.

## 4. OPTS-071 item 3: water waves

### 4.1 How water is rendered now

- Surface: `build_water_surface` (`crates/opts-bevy/src/water.rs:76-135`) creates a vertex per corner of each wet cell, at terrain grid points (60 cells per tile). A cell is wet where the level is above the ground at a corner (`water.rs:90`). Cell size is the terrain cell: 5 m default, 6.2 m (Spandau), 6.44 m (Aachen) (`terrain-rendering.md` §1; `tiles.md`, Tile size).
- Depth tint: vertex colour from depth (`water.rs:33` `depth_tint`); translucent material (`water.rs:140`).
- Normals: `smooth_normal_mesh` of the flat surface.
- Waves exist: `crates/opts-bevy/src/water/waves.rs`. Two sine trains: east, amplitude 0.06 m (`waves.rs:14`), wavelength 9.0 m, period 4 s; north, amplitude 0.04 m (`waves.rs:17`), wavelength 6.5 m, period 3 s. Scaled by depth over 1 m (`displaced_height`); zero at the shore.
- Animation: `animate_water_waves` (`waves.rs:68`) rewrites the positions of every water mesh each frame. `WaterWavesPlugin` (`waves.rs:83`) is added by `crates/opts-bevy/src/plugin.rs:136`. Each water surface gets a `WaterWaves` component at `crates/opts-world-load/src/tile_ground/water_splines.rs:60`, built by `build_water_surface` at `water_splines.rs:48`.
- Commits `d5b24fbf` (depth-scaled waves), `5b7d039e` (move the surfaces) and `bdb23f45` (mutable binding) are in this worktree's history. Only the code above was read, not the diffs.

Stale statements: `terrain-rendering.md` §7 ("No waves"), §8 row "WaterMeshBuilder ... no wave displacement", the M-0025 Phase B line for `build_water_mesh` ("no wave displacement"), and OPTS-071 item 3 all predate these commits.

### 4.2 Is vertex displacement worth it at this resolution?

Facts:
- Waves are 6 cm and 4 cm high (`waves.rs:14`, `:17`), and the normals stay flat (`waves.rs` module doc). A vertex shift of 6 cm is visible only at the shoreline silhouette.
- Grid spacing equals the terrain cell (5 to 6.44 m). A sampled sine needs at least two samples per wavelength. At 5 m cells the 6.5 m train has 1.3 samples per wavelength; at 6.2 m (Spandau) about 1.05; the 9 m train has 1.4 to 1.8. That is below the Nyquist rate. Inference: the vertices will show aliasing or a slow shimmer of the grid rather than the wave shape. Not seen in a run.
- Cost: `animate_water_waves` calls `get_mut` on every water mesh every frame, so each surface's position buffer is re-uploaded each frame. The cost scales with water vertices. Not measured here.

Public literature (OPTS-071 asks about Gerstner and sum-of-sines):

- 🌐 Gerstner (trochoidal) waves are an exact solution for periodic surface waves on deep water. The free surface is an inverted trochoid, with sharper crests and flat troughs. In computer graphics a multi-component, multi-directional extension is used, often with FFT for real-time use (S3, fetched). The same article cites Tessendorf (2001) for the FFT approach (S3, fetched; the Tessendorf notes were not reached, see §7).
- 🌐 GPU Gems chapter 1 (Finch) argues that a sum of sines is not as ad hoc as often presented; plain sines give too much roll, so Gerstner waves are used for rough seas. It cites a four-sine vertex shader (Isidoro, 2002) and three Gerstner waves (Laeuchli, 2002) (S4, snippet only).
- ❓ From general knowledge: both approaches normally need a dense mesh for horizontal (Gerstner) displacement, or compute normals analytically in the shader. A 5 m grid gives too few vertices for either to look right.

### 4.3 Recommendation (proposed)

Normal-based shading, not vertex displacement, at this grid:

1. Turn off the vertical displacement, or keep it as an option off by default, because its wavelengths are below the grid's sampling.
2. Add the wave look in the fragment stage: two or three sines as a normal perturbation, in a small WESL shader modelled on `ground_layers.wesl`. No CPU upload per frame.
3. Check the map's own `water_bump.bmp` before using it. `terrain-rendering.md` §7 says it is not read (Q-M08). Its format is ❓ and was not inspected.
4. If the owner decides "flat by decision", record that in M-0025 and close the wave item.

This is a proposal. Whether OMSI draws waves at all is open (Q-TR-03, Q-TR-05).

## 5. OPTS-071 item 4: Rheinhausen floating object

### 5.1 What the docs say

- Audit `5037f89a` F-007, "Unexplained floating crossing/object on Rheinhausen": map `Rheinhausen`, entry "Juliansberg", from user screenshots of 2026-10-10. Evidence: `abs_audit` found only bridges and `EW190` rail pieces as absolute-height objects off the terrain; `diag_audit` found triangulation direction changes spline-to-terrain error by less than 1 mm; `hp_audit` found the terrain file is final (not shaped by `.sli` profiles). Suggested action: "Get the exact camera position or an OMSI reference shot" (`docs/src/meta/audits/5037f89a-28fb-4408-8196-c2c0e3b3dd8c_2026-10-10_14-59-54.md`, F-007 block, and open question 2 near line 449).
- The critical review of 2026-10-11 lists "A-F-007 floating object on Rheinhausen: still present (no reproduction)" (`docs/src/meta/critical-review-2026-10-11.md:409`). Its own F-007 (rustdoc links) is a different finding.
- F-004 (repeater semantics, "a guess") and F-008 (sky) are separate. F-004: `tiles.md` documents the spline attachment layout and spacing measured over the corpus, with three fields still ❓ and no OMSI comparison (M-0025 line 61). F-008: weather files are read (2026-10-17, `architecture/weather.md`); the hard-coded fallback light remains (M-0025 line 63).
- Phase-4 README line 93 and M-0025 line 62 ("Reproduce and fix the floating crossing/object on Rheinhausen (needs entry point and camera position)") are still unchecked.

### 5.2 A candidate cause in the code (inference)

- `tiles.md` (height reference, rule of 2026-10-17): an `[object]` is absolute when its `.sco` has `[absheight]` or `[splinehelper]`; otherwise z is relative to the terrain. On Rheinhausen, 232 of 234 unflagged crossings on raised terrain have z ≈ terrain height (`tiles.md`, "Crossings are absolute").
- Code: absolute objects are read as absolute (`crates/opts-world-load/src/crossing.rs:66`; `has_absolute_height` used at `omsi_input/scenery.rs:29`). Parked-car placement checks it too (`tile/placement.rs:74`).
- Inference: if a crossing or road slab is placed relative to the terrain on some path the rule does not cover (for example a spline attachment), it floats by one terrain height. The audit's example (23 m terrain, 46 m result) matches that pattern. The audit probes did not test this path. Not verified.

### 5.3 What settles it

1. The entry point "Juliansberg" and one camera position, from the reporter or a saved camera. Without these there is no reproduction.
2. Reproduce in the game on the map: a screenshot at that position, and the placement log of the object (where it was placed).
3. An OMSI reference shot at the same position, from the owner's own installation (ADR-0002 forbids reading OMSI binaries; a screenshot is not that).
4. Trace the object's `.sco` flags and its placement path (`[object]`, `[splineAttachement]`, `[surface]`). Then decide.

## 6. OPTS-070: tile streaming and the frame thread

### 6.1 What runs off the frame thread on the tile path

| Work | Where | Thread | Evidence |
| :--- | :--- | :--- | :--- |
| Queue, poll, collect of parse jobs | `crates/opts-bevy/src/map_stream/coordinator.rs:48-51` (`poll`), `:101-112` (`harvest`, `block_on(future::poll_once)` at `:104`), `:114-126` (`start_queued`) | frame thread polls; tasks run on the pool | `:10` imports; `:118` `AsyncComputeTaskPool::get_or_init`; `:123` spawn |
| File read and parse of one `tile_<x>_<y>.map` | `crates/opts-bevy/src/map_stream/parse.rs:27-31` | `AsyncComputeTaskPool` | `parse.rs:26` "the body of one async chunk job" |
| Prefetch request and poll each frame | `crates/opts-world-load/src/tile/streaming.rs:19-34` (`prefetch_tiles`), called from `advance_tile_loading` at `:67` | frame thread | window `PREFETCH_WINDOW = 2` at `:13`; `:27` drops the others |
| Taking a prefetched tile | `crates/opts-world-load/src/job/lookup/tiles.rs:77-87` | frame thread | not used when Chrono overlays exist (`:83-85`) |

Prefetch covers the base file only. A tile with Chrono overlays is read again on the frame thread (`tiles.rs:83-85`, `read_tile` at `:90`).

### 6.2 What still runs in the frame

| Step | Where | Notes |
| :--- | :--- | :--- |
| Tile read fallback | `tile_build/begin.rs:20-25`; `job/lookup/tiles.rs:90-107` (`read_tile`, `std::fs::read`) | Any tile not prefetched: the first tile, overlay tiles, a failed prefetch |
| Terrain file read and parse | `crates/opts-world-load/src/tile_ground/terrain.rs:37-45` | `std::fs::read` plus `MapTerrain::parse` |
| Ground mask read and decode | `crates/opts-world-load/src/ground/discover.rs:50-72` (`std::fs::read`, `load_bevy_image`, `CpuImage::from_image`); composed at `ground.rs:29-80`, `mask_array` at `:78` | Per tile, on the frame |
| Ground array build | `crates/opts-world-load/src/ground.rs:46`; `ground/decode.rs:58-111` | Once per map, at the first tile with paint |
| Surface triangles of the tile and neighbours | `tile_ground/surfaces.rs:99-102` (`ensure_surfaces`) | One neighbour per step |
| Carve and mesh | `tile_ground/terrain.rs:127-146` | In the step; no pool |
| Terrain clones | `tile_build/steps/surfaces.rs:41-45`, `:51-58` | Two clones of `TileTerrain` per tile |
| Spline and scenery parse | `crates/opts-world-load/src/job/lookup/assets.rs:23` (`.sli`), `:54` (`.sco`); textures at `crates/opts-bevy/src/model/texture_load.rs:142` | Synchronous, cached by path |
| Object build, meshes, materials, entities | `tile_build/steps/objects.rs:9-57`, `tile_build/steps/ground.rs` | Main thread; needs `Assets` and `Commands` |
| Registries and index insert | `tile_build/steps/surfaces.rs:93-108`, `ground_height.rs:16-31` | Main thread; `Commands` |

The budgeted build (`tile_build.rs`, `advance`, `FrameBudget` at `:116`) splits these into steps. A single step, for example the terrain material, is not split.

Not on the tile path, for completeness:
- `crates/opts-world-load/src/respawn/entry_index.rs:89`: `std::thread::spawn` for entry-point resolution over the tile files, once per map.
- `crates/opts-bevy/src/texture/chain_cache/store.rs:134`: one background prune thread on first use.
- `crates/opts-game/src/map_profiles/static_profile.rs:79` and `session/finish.rs:53`: `std::thread::Builder::spawn`. Purpose not read in this pass.
- `crates/opts-bevy/src/hot_reload/systems.rs:39` and `capture/*`: `AsyncComputeTaskPool`, not tile data.
- `crates/opts-game/src/new_game_screen/*` and `home/hero.rs`: `IoTaskPool`, menus only.

### 6.3 What the measurements say

Source: `docs/src/architecture/streaming-performance.md` (M-0089). These are the project's measurements; this note did not measure anything.

- §4 and §5: "tile.read_parse is 1.3 % of a build (20 ms over 55 tiles)", and prefetch of the file read and parse alone is "not worth a step of its own". The async prefetch was nevertheless delivered (commit `35d79b84`, M-0024 status), and M-0024 says its frame-time effect "is not measured".
- §9: the in-game terrain stage was 59 % of build time in the first measurement. After step 2 the stage totals 471 ms over 55 tiles (longest 21.9 ms, of which `terrain.surfaces` is 162 ms). Driving result: worst frame 36.9 ms, zero frames above 50 ms.
- §3 and §8: the loading screen's long frames are cold model and texture loads (`o3d.parts_miss`), up to 62 ms per model. Frames of 0.3 to 0.9 s with no tile build in them are unexplained (Q-SP01).
- §9: "Steps 3 and 4 ... target the loading screen's cold objects, not the driving stalls."

Conclusion on the data: for driving, the measured worst frame is within the 50 ms target, so this data does not support more threading. For the loading screen, the cost is cold model work, which the async parse does not move. The data does not support doing more on the tile parse path.

Limits (stated in the doc or here): one machine (16 cores), one dense map (Spandau), one 60 s flight per leg, radius 1 fallback, no traffic, no pedestrians (§1; Q-SP03, Q-SP04). The doc's numbers do not show the repetitions and idle-machine gate of the measurement protocol.

### 6.4 Bevy's own guidance

- 🌐 bevy_tasks: `AsyncComputeTaskPool` is for CPU work that may span frames; work that need not finish for the next frame goes there. `ComputeTaskPool` is for work that must finish before the next frame, and `IoTaskPool` for IO-bound work (S2, snippet only: docs.rs did not resolve from this session).
- 🌐 Bevy's async compute example (`examples/async_tasks/async_compute.rs`, main branch, fetched; not pinned to the repository's Bevy version) says not to use `future::block_on(poll_once)` to check task completion, because it is expensive and can block, and to use `check_ready` instead (S1, fetched).
- The repository polls with `block_on(future::poll_once(task))` in `map_stream/coordinator.rs:104`, and in `capture` and `hot_reload`. That is the pattern the example warns against. Whether it costs measurable time here is not measured. `check_ready` is already used by the new-game-screen code (`new_game_screen/trips.rs:13`, `thumbnails.rs:16`).

### 6.5 Is the "Done when" clause met?

OPTS-070 "Done when":
1. "The tile build for a new tile runs off the frame thread, or the card records the measurement that makes it unnecessary."
2. "The integration test named in M-0024 exists and passes, or the card names its replacement."

Clause 1:
- The build does not run off the frame thread, and by design it cannot: `streaming-performance.md` §4 lists the main-thread work (`Assets` insert, `Commands`, registries, handles). The issue allows the second branch.
- The measurement is recorded in M-0089 and `streaming-performance.md` §9 (36.9 ms worst, zero above 50 ms, Spandau). That satisfies the literal wording for the build. It does not cover the prefetch that the first branch refers to; its frame-time effect is "not measured" (M-0024).
- Weak points: one map, one machine, one flight pair, no traffic (Q-SP03), no repetitions shown. M-0186 and the 2026-12-11 perf audit still cite 40 to 80 ms spawn spikes and 23 ms `propagate_parent_transforms` spikes (`performance-profiling.md:33-36`). That record is from a Bad Hügelsdorf profile of an earlier date, and the spikes are in Bevy's `Main` schedule, which the OPTS stream spans do not cover. Whether Spandau behaves the same way is untested.
- Verdict: the clause can be met with a short owner decision. Either accept the Spandau evidence, or require one run with traffic and one on a second map, and measure the prefetch on and off with the M-0089 protocol.

Clause 2:
- `crates/opts-bevy/tests/map_stream_sync.rs` exists. It tests the coordinator only: missing-file error, duplicate refusal, in-flight limit, zero limit, cancel, empty bytes, missing path, retain (`:29-120`). It does not stream tiles or test eviction. The game-side `crates/opts-game/tests/tile_loading_tests.rs` covers the budgeted build (M-0089) and residency.
- The test was not run here (no build). Whether it passes is unknown from this note.
- Verdict: the file exists, so the card's "does not exist" is stale. The owner may prefer the card to name `tile_loading_tests.rs` as the replacement for the streaming part.

## 7. Still open

| Question | Who or what can settle it | Exact next step |
| :--- | :--- | :--- |
| Single height service: `GroundIndex::height_at` as the one path? | Owner, with the articulation owner (M-0053) | Decide; re-run `crates/opts-ground-height/tests/height_service.rs`; then remove the TEMPORARY path at `sample.rs:11-12` |
| Is the per-tile terrain clone needed for object placement? | Map-streaming owner | Replace `surfaces.rs:41` with a lookup into the resident index; check memory and placement tests |
| Visible normal seam at a sloped border (Q-TR-01) | Owner or a tester with the game and an OMSI reference | Screenshot at a sloped border, after and during streaming, with a camera position |
| Height steps at borders: `tiles.md` line 453 vs `terrain-rendering.md` §1 and §8 | Docs owner, with the corpus probe | Re-run the border census on one map; state one number in both files |
| Do waves exist in OMSI, and at what scale? (Q-TR-03, Q-TR-05) | Owner with an OMSI reference screenshot | Screenshot of a flat water tile at a shore, two frames apart |
| Water normal map: is `water_bump.bmp` usable, and what format? (Q-M08) | Format work | Document the bump map's format from the docs, then decide |
| Rheinhausen cause | Reporter of "Juliansberg" | Entry point, camera position, saved screenshot; then the trace in §5.3 |
| Frame-time effect of the async prefetch | Performance owner, with the M-0089 driver | Spandau flight with the prefetch on and off (a build switch, or a worktree at the parent of `35d79b84`), idle machine, five repetitions |
| Traffic and pedestrians in the streaming numbers (Q-SP03) | Performance owner | Repeat the Spandau flight with traffic and pedestrians on |
| Which Main-schedule spikes remain (`propagate_parent_transforms`) | Performance owner | Bevy system timing (`OPTS_SYSTEM_TIMING`, `performance-profiling.md`) during a Spandau flight |
| Is `block_on(poll_once)` in `coordinator.rs:104` measurable? | Performance owner | Span around `harvest` in the stream trace, with 16 tasks in flight |
| The two thread spawns in `opts-game/src/map_profiles` | Not read in this pass | Read `static_profile.rs:79` and `session/finish.rs:53` |

## 8. Follow-ups for other files

Stale lines and wrong claims found while reading. Not edited here (outside the owned files).

| File | Line or section | Problem |
| :--- | :--- | :--- |
| `docs/dev/issues/OPTS-070-tile-streaming-async-jobs.md` | Evidence bullet 1 | Stale: `streaming.rs` has `prefetch_tiles` at `:19-34`, which uses the pool through `TileParseCoordinator`. "No `AsyncComputeTaskPool` in the tile path" is stale. |
| `docs/dev/issues/OPTS-070-tile-streaming-async-jobs.md` | Evidence bullet 2 | Stale: `crates/opts-bevy/tests/map_stream_sync.rs` exists (coordinator tests). |
| `docs/dev/issues/OPTS-070-tile-streaming-async-jobs.md` | Problem | Partly stale: `crates/opts-bevy/src/map_stream.rs` exists. `TileGridManager` and `TileChunk` remain absent. |
| `docs/dev/issues/OPTS-071-terrain-height-service-and-water.md` | Evidence bullet 1; Problem 1 | Stale: see §2.2. |
| `docs/dev/issues/OPTS-071-terrain-height-service-and-water.md` | Problem 2; Next 2 | Stale: normals are stitched (`border_normals.rs:41-57`; test `terrain_normals.rs`). |
| `docs/dev/issues/OPTS-071-terrain-height-service-and-water.md` | Problem 3; Evidence bullet 3 | Stale: waves exist (`water/waves.rs`, `plugin.rs:136`, `water_splines.rs:60`). |
| `docs/src/roadmap/phase-4/M-0025.md` | Status line; lines 51, 52 | Stale: "no wave displacement", "the game still uses its own `GroundIndex`", and normal stitching listed as open (the same status line says it is done). |
| `docs/src/roadmap/phase-4/M-0024.md` | Phase B; "Verified as already satisfied" | Stale: "`AsyncComputeTaskPool` is not used for tiles" (now used for the prefetch). |
| `docs/src/architecture/terrain-rendering.md` | §7; §8 | Stale: "No waves"; "no wave displacement". |
| `docs/src/architecture/terrain-rendering.md` | §1 | "The streamer does not stitch borders ... cracks or cliffs": normals are stitched; heights are not (§8 says so). Reword. |
| `docs/src/architecture/terrain-rendering.md` | §5 | Path `opts-game::ground_height` is stale: `opts-ground-height/src/ground_height/query.rs`. |
| `docs/src/formats/map/tiles.md` | line 453 | "its edge heights match between neighbours at any pitch" conflicts with `terrain-rendering.md` §1 and §8 (9 to 26 % of border rows differ). |
| `docs/src/architecture/streaming-performance.md` | §4 | Stale: "`stream_budget::FrameBudget` ... not used by the streamer". `advance_tile_loading` takes `&mut FrameBudget` (`tile/streaming.rs:61-66`). Paths under `opts-game/src/in_game/omsi_world/` are stale; the code is in `opts-world-load/src/tile_build.rs`. |
| `docs/src/architecture/streaming-performance.md` | §5 table, row "Prefetch of the file read and parse alone" | Stale: the prefetch was delivered (`35d79b84`) against this row's recommendation, and the doc does not say so. |
| `docs/src/roadmap/phase-20/M-0190.md` | Scope bullet 1 | Premise stale. `compose_tile_ground` (`crates/opts-bevy-ground/src/compose.rs:20`) is called only by a test and a benchmark. The tile path calls `compose_tile_material` (`tile_ground/terrain.rs:82`, `ground.rs:29`), which builds per-tile masks as a GPU array (`ground.rs:78`). The per-pixel CPU loop named in the card is not on the frame path. |
| `docs/src/roadmap/phase-20/M-0186.md` and the perf audit | "40 to 80 ms" spawn record | Cited from `performance-profiling.md:33-36`, a Bad Hügelsdorf profile of an earlier date. Not from Spandau; say so, and say which measurement is newer. |
| `docs/src/architecture/performance-profiling.md` | Findings table | No date on the findings. Add one. |

## Sources

| ID | Title | URL | How read | Accessed 2026-12-23 |
| :--- | :--- | :--- | :--- | :--- |
| S1 | Bevy example `async_compute.rs` (main branch) | https://raw.githubusercontent.com/bevyengine/bevy/main/examples/async_tasks/async_compute.rs | fetched (text read; version not pinned) | 2026-12-23 |
| S2 | bevy_tasks crate documentation | https://docs.rs/bevy_tasks/latest/bevy_tasks/ | snippet only (search result; fetch failed: host did not resolve from this session) | 2026-12-23 |
| S3 | Gerstner wave (English Wikipedia) | https://en.wikipedia.org/wiki/Gerstner_wave | fetched (text read via curl) | 2026-12-23 |
| S4 | GPU Gems, chapter 1, Effective Water Simulation from Physical Models | https://developer.nvidia.com/gpugems/GPUGems/gpugems_ch01.html | snippet only (search result; fetch failed: host did not resolve) | 2026-12-23 |
| S5 | Tessendorf, Simulating Ocean Water, course notes 2004 | https://jtessen.people.clemson.edu/reports/papers_files/coursenotes2004.pdf | snippet only (search result; fetch failed: host did not resolve) | 2026-12-23 |

Repository sources are cited inline by path and line. No OMSI file was opened. No game run, build or test was executed.
