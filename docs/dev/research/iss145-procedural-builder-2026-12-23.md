# OPTS-145: procedural builder and asset library: open questions

| Field | Value |
| :--- | :--- |
| **Issue(s)** | [OPTS-145](../../planning/issues/epics/OPTS-145-epic-editor-procedural-builder-and-asset-library.md); cards [M-0181](../../src/roadmap/phase-14/M-0181.md), [M-0051](../../src/roadmap/phase-6/M-0051.md), [M-0137](../../src/roadmap/phase-14/M-0137.md); decisions [0062](../../decisions/0062-editor-s1-start-and-loader-home.md), [0063](../../decisions/0063-editor-element-ids.md) |
| **Date** | 2026-12-23 |
| **Base commit** | `99709fa0` |
| **Scope** | Desk research: repository and public sources. No build, no game run, no OMSI installation. |
| **Status** | Research; proposals need the owner's decision |

Tags: [K] code fact (file:line opened at this commit), 🌐 public literature, 📚 community fact, ❓ unverified or from general knowledge. Source read modes are in section 9.

## 1. Summary

| Question | Answer | Confidence | Evidence section |
| :--- | :--- | :--- | :--- |
| Q1: what the native model can hold | Only objects (position, heading, pitch, roll, `.sco` path, string variables) and the project manifest (name, next free ID). No splines, attachments, rules, terrain, water, light maps, ground masks, trees or grass. | high | 2 |
| Q2: method per generator | Streets: arc + linear-curvature spiral alignment, cubic lane width (OpenDRIVE). Rails: parameters from EBO §6 and BOStrab §15, numbers not yet verified. Houses: CGA shape / split grammar. Vegetation: Bridson Poisson-disk sampling. Roofs: straight skeleton. WFC is not needed for v1. | medium (method), low (rail numbers) | 3 |
| Q3: determinism and RNG | The project already has a SplitMix64 generator (`opts-traffic-density/src/rng.rs`), re-exported to the traffic crate. Workspace `Cargo.lock` has `rand` 0.9.5 and 0.10.3 only as transitive Bevy and other dependencies. `rand` documents that `StdRng` and `SmallRng` are not portable. Recommendation: reuse SplitMix64 with a golden test; do not add `rand`. | high | 4 |
| Q4: regeneration with manual edits | No published approach was retrieved for Houdini. Unreal PCG and Blender show seed and per-element ID rules. Repository facts block a naive rerun: UUID v7 (decision 0063) is time-ordered, so a rerun would mint new IDs. Proposal: stable keyed IDs for generated elements, plus an override layer keyed by those IDs. | medium | 5 |
| Q5: asset library format and licences | TOML index with licence per asset. Poly Haven, ambientCG and Kenney state CC0 on their own pages (snippets). OpenStreetMap data is ODbL: attribution and share-alike for adapted databases. Whether derived roads are a "produced work" or an "adapted database" is a legal question for the owner. | medium | 6 |
| Proposed generator order | 1 vegetation scatter, 2 houses, 3 streets, 4 walkways, 5 rails. Order follows the schema gaps in section 2. | medium | 7 |

## 2. Q1: what the native model can hold

### 2.1 Native types that exist

| Item | Evidence |
| :--- | :--- |
| Schema version constant `NATIVE_TILE_SCHEMA = 1` | [K] `crates/opts-model/src/native_tile.rs:15` |
| `NativeObject`: `id_code: u64`, `sco_file: String`, `position: [f32; 3]` (X easting, Y northing, Z elevation, metres), `heading_deg`, optional `pitch_deg` and `roll_deg`, `flag: i32`, `string_vars: Vec<String>` | [K] `crates/opts-model/src/native_tile.rs:27`, fields at lines 31 to 58 (`:31` sco_file, `:33` position) |
| `NativeTile { schema, objects: Vec<NativeObject> }` | [K] `crates/opts-model/src/native_tile.rs:52`, `:58` |
| The module doc lists what is not in the schema: "splines, attachments, rules, terrain, water and light maps" | [K] `crates/opts-model/src/native_tile.rs:7` |
| IDs are checked to lie in `1..=i64::MAX` on read and write, with errors, not panics | [K] `crates/opts-model/src/native_tile_toml.rs:9` to `:11`, `check_ids` at `:27` |
| `ProjectManifest { schema, name, next_free_id: u64 }`, checked on read and write | [K] `crates/opts-model/src/project_manifest.rs:32` (field), manifest type at line 24 |
| Scenery object `[tree]` data (texture, min and max height, width ratio) exists, but as an OMSI-derived record, not a native type | [K] `crates/opts-model/src/scenery.rs:45` to `:48`; `crates/opts-model/src/scenery_data.rs:5` to `:17` |

### 2.2 OMSI-derived records (import side, not native)

These are plain values copied from the OMSI parser (M-0177). They are not the native schema, and the native tile does not reuse them.

| Record | Holds | Evidence |
| :--- | :--- | :--- |
| `MapTileRecord` | header flags, objects, splines, rules, attachments, `terrain_aligned` | [K] `crates/opts-model/src/map_tile.rs:36` to `:48` |
| `MapSplineInstanceRecord` | flag, `.sli` file, `id_code`, `conn_id_1/2`, position, heading, length, radius, start and end gradient, height profile flag, raw parameters | [K] `crates/opts-model/src/map_spline.rs:5` to `:34` (fields `:17`, `:23`, `:25`) |
| `MapTerrainRecord` | `grid_cells`, row-major `heights: Vec<f32>` | [K] `crates/opts-model/src/map_terrain.rs:8`, `:10` |
| `MapWaterRecord` | four corner levels and bilinear `level_at` | [K] `crates/opts-model/src/map_terrain.rs:19` |
| `SplineRecord` (profiles) | `[heightprofile]`, `[path]`, rail extras | [K] `crates/opts-model/src/spline.rs:9` to `:32`; `crates/opts-model/src/spline_profile.rs:1` to `:3` |

### 2.3 Missing for each generator

| Needed by | Missing native element | Status in repo |
| :--- | :--- | :--- |
| All generators | project-level ground height (terrain) to place objects on the ground | terrain native layout open: [content-maps.md §3](../../src/editor/content-maps.md#3-terrain) |
| Houses | a native mesh or a `.sco` per house variant; native mesh format | open: [content-assets.md §1](../../src/editor/content-assets.md#1-meshes) |
| Vegetation (trees, shrubs) | none beyond `NativeObject`, if tree objects are `.sco` files from the library | available now, see section 7 |
| Streets, walkways | native spline segment (position, heading, length, radius, gradients, profile file, persistent ID); `conn_id` links | not in schema; blocked on the segment layout ❓: [content-maps.md §6](../../src/editor/content-maps.md#6-splines-and-attachments) |
| Walkways | attachments and helper splines (kerbs, sidewalks) | helper semantics partly open ❓ (same page) |
| Rails | spline with track profile, switches (`[path]` type 2, switch position) | same as streets, plus `[path]` lanes; `SplineRailEnhRecord` exists only in the import-side profile record (`crates/opts-model/src/spline_profile.rs:67`) |
| Grass | no type at all | no native record |
| Rules and lanes for road traffic | `[rule]` blocks | not in schema ([content-maps.md §7](../../src/editor/content-maps.md#7-traffic-rules-and-signals)) |

Conclusion for Q1: a generator that places existing `.sco` objects at computed positions (vegetation) fits the current `NativeObject` as it stands. Streets, walkways and rails need the spline segment record first. Houses need a native mesh or a `.sco` per variant first.

Note on decision 0063: it fixes the ID rule for native splines (UUID v7) but not the segment fields. So the spline record is still open even though the IDs are decided.

## 3. Q2: method per generator

### 3.1 Streets: alignment and lane widths

| Item | Finding | Tag | Source |
| :--- | :--- | :--- | :--- |
| Spiral (clothoid) joins a line to an arc. Curvature varies linearly with arc length between a start and an end curvature. | As described in the ASAM OpenDRIVE 1.8.0 spiral section. The 1.7 text was not read; the search returned the 1.8.0 page only. | 🌐 snippet | S6 |
| Lane width is a cubic polynomial in `ds` from the start of a width element: `a + b·ds + c·ds² + d·ds³`. | ASAM 1.8.0 lane geometry section (search snippet). OpenDRIVE 1.7.0 is described as backward compatible with 1.6.1. | 🌐 snippet | S7 |
| German urban street standard RASt 06: no numeric values retrieved. One secondary PDF gives 2.10 m as a minimum footway width for street spaces without facades; it does not say the value comes from RASt 06. | Not verified. The RASt 06 text is sold by FGSV; the 2006 edition is reported as out of print or under revision. | ❓ | S11 |

Inputs for an editor tool: centreline polyline or start point, heading, and per segment a radius or a length. Lane list with width, type (car, bus, bike, footway) and direction. Output: spline segments (section 2.3), one per segment, plus lane records for the profile.

Simplest first version: straight segments and circular arcs only (radius 0 is straight, per `map_spline.rs` `radius_m`). Add a spiral at the joins as a second step, computed with a fixed number of samples so it is deterministic. Cost: O(segments) for layout; sampling is O(samples per segment).

### 3.2 Rails: geometry limits

| Item | Finding | Tag | Source |
| :--- | :--- | :--- | :--- |
| BOStrab §15 Abs. 2 says curve radii should be favourable for high speed, and that the design speed can be adapted to the street use and urban setting, so radii can vary by section. | Search snippet of the official text. | 🌐 snippet | S8 |
| Federal EBO §6 covers curve radius, cant (Überhöhung), ramp slope and transition curves. A search snippet gives a cant limit of 180 mm and a radius value of 300 m, and also 180 m, and a ramp slope of 1:400 and 1:300. The snippets contradict each other. | Not verified. The numbers must not be used until the official §6 text is read. | ❓ conflicting snippets | S9 |
| The Bavarian state version (BayEBOA §6) gives a different radius and cant for standard gauge. | Shown only to show that state texts differ. Not applicable to a national default. | 🌐 snippet | S10 |
| BOStrab §15 and EBO §6 are different regimes: BOStrab for tram and urban light rail, EBO for mainline. The generator needs one profile per regime. | Inference from the two legal texts. | inference | S8, S9 |

Inputs: polyline or street spline to follow, gauge, regime (tram or mainline), minimum radius, maximum cant, maximum gradient, switch geometry (none in v1). Output: track spline segments with profile `[path]` type 2 (rail, per `scenery_path.rs`), and switch records later.

Simplest first version: straight and arc track with a fixed radius and no cant, with the limits as parameters that the validator checks. Limits are filled from the official text, never from a snippet.

Cost: O(segments). Validation of the limits is O(segments).

### 3.3 Houses: shape grammar

| Item | Finding | Tag | Source |
| :--- | :--- | :--- | :--- |
| Müller, Wonka, Haegler, Ulmer, Van Gool, "Procedural Modeling of Buildings", SIGGRAPH 2006, ACM TOG 25(3), pp. 614–623. Introduces CGA shape: production rules that refine a design step by step; described as an extension of set grammars. | DOI record and a library catalogue entry (search snippet). The full text was not read. | 🌐 snippet | S1 |
| Split grammars (rule that divides a shape along one axis into parts with given sizes, for example floor and facade). | Not retrieved. From general knowledge: Wonka et al. 2003 "Instant architecture" is the usual reference. | ❓ general knowledge | none |

Inputs: footprint polygon (rectangle in v1), number of floors, floor height, facade width, roof type, library of facade parts (window, door). Output: `NativeObject` records referencing `.sco` variants from the library, or a mesh (blocked, section 2.3).

Simplest first version: rectangle footprint, one storey count, a flat facade split with fixed bays, a gable or flat roof chosen from a list. Complexity: O(facade parts) per house.

### 3.4 Roofs: straight skeleton

| Item | Finding | Tag | Source |
| :--- | :--- | :--- | :--- |
| A straight skeleton represents a polygon by straight segments. It is used to build roofs from footprints. Defined for simple polygons by Aichholzer et al. (1995). | Wikipedia article, read as text. | 🌐 fetched | S14 |
| Complexity for planar straight-line graphs: O(n³ log n), or more precisely O((n² + f) log n) with n vertices and f faces, per Aichholzer et al. The article states this. | As stated in the article. | 🌐 fetched | S14 |

Simplest first version: gable and hip roofs of rectangles only, which needs no general skeleton. Use a general skeleton only for L-shaped footprints later.

### 3.5 Vegetation: Poisson-disk sampling

| Item | Finding | Tag | Source |
| :--- | :--- | :--- | :--- |
| Bridson (2007), "Fast Poisson Disk Sampling in Arbitrary Dimensions", SIGGRAPH 2007 sketch. A modification of dart throwing gives Poisson-disk samples in O(N) time, and it generalises to any dimension. | Abstract text from a search snippet. The sketch page number differs between sources; the exact page was not confirmed. | 🌐 snippet | S2 |

Inputs: area (polygon or tile rectangle), minimum spacing per species, density, exclusion polygons (roads, buildings, tree-free zones), height from terrain (blocked, section 2.3), seed. Output: `NativeObject` per plant with `sco_file` from the library and a heading from the seed.

Simplest first version: one species, uniform spacing, rectangular area, exclusion by axis-aligned rectangles. Use Bridson's grid and active list. Terrain height and exclusion by polygon come later.

Caveat: Bridson's algorithm draws from an RNG, so it must use the seeded generator of section 4.

### 3.6 Wave function collapse

| Item | Finding | Tag | Source |
| :--- | :--- | :--- | :--- |
| WFC: observe the cell with the lowest Shannon entropy, collapse it to a state, then propagate constraints. Repository licence: MIT (Maxim Gumin, 2016). | README and LICENSE, read from GitHub raw. | 🌐 fetched | S12, S13 |
| Simple tiled model: tile adjacency lists derived from edge labels or from symmetry (D4). | README. | 🌐 fetched | S12 |

Recommendation: not for v1. Houses and streets are rule-driven. WFC would add a tile-set authoring problem and a contradiction (dead-end) handling step. Revisit for facade fill once the house grammar exists. Licence MIT means code could be reused with notice; no code is copied here.

## 4. Q3: determinism and the RNG

| Finding | Evidence | Source ID |
| :--- | :--- | :--- |
| Rule: every random choice comes from a seeded generator; no unseeded sources in non-test code. A search at the page date found none. | [K] `docs/src/architecture/determinism-replays.md:39` (section 3) | |
| Traffic world owns one generator, seeded at construction. | [K] `crates/opts-traffic/src/agent/world.rs:18`, `:61` (`Rng::new(seed)`) | |
| The generator is SplitMix64 (a small deterministic generator, with `new(seed)`, `next_u64`, `next_f64`, `below`). Module doc: "reproducible without a dependency." | [K] `crates/opts-traffic-density/src/rng.rs:1` to `:60` | |
| Re-exported to the traffic crate through the lanes crate. | [K] `crates/opts-traffic-lanes/src/lib.rs:17`; `crates/opts-traffic/src/lib.rs:38`, `:67` | |
| A second copy of SplitMix64 exists in the passenger model. | [K] `crates/opts-sim-passenger-model/src/rng.rs:3`, `:5` | |
| A stable hash of parts, "stable across runs and platforms", in the repaints crate (no claim here about all its callers). | [K] `crates/opts-repaints/src/seed.rs:3`, `instance_seed` at `:6`, `name_seed` at `:21` | |
| `rand` is not a direct dependency of any crate in the workspace (no `rand` in `Cargo.toml` files). | [K] search of all `crates/*/Cargo.toml` and root `Cargo.toml` | |
| Lockfile entries: `rand` 0.9.5 (used by `ashpd`, `rav1e`) and `rand` 0.10.3 (used by `bevy_ecs`, `bevy_math`, `glam`, `bevy_shape`); `uuid` 1.28.0 (used by Bevy crates, `zbus`, `gilrs`). | [K] `Cargo.lock:6959`, `:6969`, `:8337`; dependency lists searched in the same file | |
| `rand` book: `StdRng` and `SmallRng` are documented as non-portable; their algorithms may change in any release; `ChaCha8Rng` is the named choice when results must be reproducible. Changes to a portable item's output are treated as breaking. | 🌐 snippet (search result of the rand book and docs.rs README); the book page itself did not load in this session. | S3, S5 |
| Floats: results can vary by platform, especially for transcendental functions. | 🌐 snippet, same source as above. Also [determinism §7](../../src/architecture/determinism-replays.md): bit equality is claimed only for the same build on the same machine. | S3 |

Recommendation (proposed):

1. Use one generator for the editor: SplitMix64, as in `opts-traffic-density/src/rng.rs`. Its algorithm is short and fixed, so output is stable with no version risk.
2. Do not add `rand`. If it is ever added, use `rand_chacha::ChaCha8Rng` (a named generator), never `StdRng` or `SmallRng`.
3. Put the shared generator in a layer that `opts-model` and `opts-edit` may use. `opts-model` is L1 and cannot depend on `opts-traffic-density`; `opts-types` (L1) is the candidate. Moving it is an owner decision. Today the copy in `opts-sim-passenger-model` shows the duplication risk.
4. Seed per generator run: `seed = hash(project seed, generator id, parameters)`, then one stream per generator. Derive per-element draws by element key, not by draw order, so that adding one element does not shift the others (section 5).
5. Golden test: fixed seed, fixed output values for the first N draws, plus a bit-equality test that runs the generator twice. The test shape follows [determinism §6](../../src/architecture/determinism-replays.md).

Floats: use `f64` for layout; the bit-equality claim holds only for one build, as in [determinism §7](../../src/architecture/determinism-replays.md#7-platform-assumption).

## 5. Q4: regeneration with manual edits

### 5.1 What the repository has now

| Finding | Evidence | Source ID |
| :--- | :--- | :--- |
| Undo covers moves only. Each entry is `(id_code, from)`. There is no command type, no redo. | [K] `crates/opts-edit/src/history.rs:15` (struct), `:45` (`undo`); `Applied` at lines 8 to 11 | |
| `TileDocument::move_object(id_code, to)` returns the old position. | [K] `crates/opts-edit/src/tile/mod.rs:58` | |
| The journal records saves only: `Begin`, `Commit`, `Recovered`. The architecture page wants a command journal (`to_journal`). | [K] `crates/opts-edit/src/project/journal.rs:15` to `:30`; [architecture §4](../../src/editor/architecture.md#4-commands-undo-journal) | |
| Element IDs: objects take the next free integer (manifest); new splines take UUID v7, which is time-ordered. | [K] `docs/decisions/0063-editor-element-ids.md` (Decision 1 to 4); `project_manifest.rs:32` | |

### 5.2 Published approaches (what was retrieved)

| Tool | What the official text says | Tag | Source |
| :--- | :--- | :--- | :--- |
| Unreal Engine PCG | "Generate Seed" settings take a seed from a random stream, a constant string, or a source attribute. A `reset_seed_per_input` option resets the seed for each input, so the result does not depend on input order. | 🌐 snippet (API docs) | S21 |
| Blender geometry nodes | The Random Value node draws per element by default, using the element ID (or index) as input. A fixed value on the ID input gives one value for the whole set. The manual warns that random values are not guaranteed unique. | 🌐 snippet (manual) | S22 |
| Houdini | Not retrieved. The Wikipedia article fetched has no procedural-workflow detail. | ❓ not found | S15 |

The retrieved sources give the seed and ID rules. They do not describe how a human edit survives a re-run. That part is the proposal below, not a published method.

### 5.3 Repository fact that blocks a naive rerun

Decision 0063 says new native splines get UUID v7, which is time-ordered. A generator that reruns would mint new UUIDs and lose the link from a manual edit to its spline. Integer IDs from the next-free counter have the same problem: a rerun allocates new numbers.

### 5.4 Proposal (not from a source)

1. **Generator record.** Store the generator's kind, parameters, and seed in a native record in the project, with its output keys.
2. **Stable element key.** Each generated element has a key: `(generator id, role, index path)`, e.g. `house 12 / facade / bay 3`. Do not key on output order.
3. **Stable element ID.** Map each key to an ID, stored in the generator record so reruns reuse it. For objects, the ID must lie in `1..=i64::MAX` and be drawn from the one ID space of decision 0063 (point 3). For splines, a name-based UUID (version 5 or 8, ❓ from general knowledge, not checked against RFC 9562) would be stable. Decision 0063 names only v7, so this needs an amendment.
4. **Override layer.** A manual move or edit is stored as an override keyed by the stable ID, not inside the generated output. A rerun regenerates, then applies overrides by ID.
5. **Orphans.** An override whose key no longer exists is reported and kept, not deleted.
6. **Undo.** A regeneration is one command with one undo step. Undo restores the previous generated set and overrides. This needs the command type of [architecture §4](../../src/editor/architecture.md#4-commands-undo-journal), which does not exist yet (section 5.1).

## 6. Q5: asset library

### 6.1 Format proposal (proposed, fits opts-model)

A project folder `assets/` with one TOML index. Meshes and textures keep their native formats, which are open ([content-assets §1](../../src/editor/content-assets.md#1-meshes)).

```toml
# assets/index.toml (proposed shape, not a schema)
schema = 1

[[asset]]
id = "tree.birch.01"          # stable string key, unique in the project
category = "vegetation"       # house | track | path | road | vegetation | prop
sco_file = "assets/sco/birch_01.sco"   # native reference, same rule as NativeObject.sco_file
source = "original"           # original | cc0 | odbl-derived | imported (with licence)
licence = "CC0-1.0"           # SPDX-style id, or "project-original"
licence_url = ""
author = ""
sha256 = ""                    # of the referenced file, for drift checks
```

Rules: a category must match the generator that uses it; a missing file or a wrong category is a warning, not a crash (M-0181 acceptance 3). The library is project-local; it is not shipped inside the binary.

### 6.2 Licences of candidate sources (checked)

| Source | Licence as stated | Attribution | Tag | Source |
| :--- | :--- | :--- | :--- | :--- |
| Poly Haven | CC0 for all assets; commercial use allowed; the site terms still apply to the site, not the assets | not required; a link is asked for | 🌐 snippet (license and FAQ pages; the pages did not load in this session) | S17, S18 |
| ambientCG | CC0 1.0 for downloadable files and preview renders | not required | 🌐 snippet (docs page) | S19 |
| Kenney | game assets on the asset pages are public domain (CC0) | not required; appreciated | 🌐 snippet (support page and asset pages) | S20 |
| OpenStreetMap data | ODbL 1.0: attribution, share-alike for an adapted database that is used publicly, keep-open for redistribution | attribution required | 🌐 fetched secondary (Wikipedia article on ODbL); primary ODC page not fetched | S16 |

Each candidate asset must be checked on its own page at the time of import; the licence of a pack can differ from its site. The OMSI assets are excluded by ADR-0002 and CLAUDE.md §8.

### 6.3 OpenStreetMap and ODbL: what it means here

* OSM-derived road geometry in a native map is an adapted database under ODbL if it is published. Share-alike would then apply to the adapted database, which may conflict with a licence the project wants for map files. ❓ This is a legal reading that the owner must confirm with counsel; this note does not decide it.
* Recommendation (proposed): no OSM import in v1. If it comes later, keep OSM-derived splines in a separate, attributed layer with the ODbL notice in the project, and never mix them silently into original content.

## 7. Recommended order of generators (proposed)

| Order | Generator | Why this place | Blocked by |
| :--- | :--- | :--- | :--- |
| 1 | Vegetation scatter (Poisson disk, one species, rectangle area) | Fits `NativeObject` now; no spline or terrain needed for the first version (flat Z, marked as a limit) | Library entries for one tree `.sco` (needs a licensed or original asset) |
| 2 | Houses (rectangle footprint, flat facade split, gable or flat roof) | Output is `NativeObject` referencing library `.sco` variants | Native mesh or `.sco` variant format; asset library |
| 3 | Streets (straight and arc, lane list) | First use of the spline segment record | Native spline segment layout (not in schema) |
| 4 | Walkways (offset of a street, footpath lane) | Needs streets and helper splines | Step 3; helper semantics partly open ❓ |
| 5 | Rails (track along a street or free polyline, limits from EBO §6 or BOStrab §15) | Needs the spline record and profile type for rail; limits need the official text | Step 3; verified limit values |

Grass is not in the native model at all; it should follow vegetation once a grass record exists. Roofs with a straight skeleton (section 3.4) come after gable and flat roofs.

## 8. Still open

| Question | Who or what can settle it | Exact next step |
| :--- | :--- | :--- |
| Native spline segment layout (fields, ID rule, `conn_id`) | Owner; [strategy §7](../../src/editor/implementation-strategy.md#7-open-questions-not-yet-answered) item 1 is decided, segment fields are not | Write the segment record in `opts-model` and a round-trip test; decide fields in a spec under `docs/src/editor/` |
| Native mesh and texture formats | Owner; [content-assets §1](../../src/editor/content-assets.md#1-meshes), strategy items 2 and 3 | Owner decision; until then houses use library `.sco` variants |
| Terrain height for placed objects | Owner; [content-maps §3](../../src/editor/content-maps.md#3-terrain) | Decide native heightfield; until then vegetation uses flat Z |
| BOStrab §15 and EBO §6 numeric limits (radius, cant, ramp, gradient) | A reader with access to gesetze-im-internet.de (blocked in this session) | Read `strabbo_1987/__15.html` and `ebo/__6.html` in full; put the values, with dates, in a rail spec |
| RASt 06 lane and footway widths | FGSV (paid text) or a library | Read the current edition or a state guideline that cites it; record the edition |
| Müller et al. 2006 and Bridson 2007 full text | Reader with access to the ACM library and the UBC PDF | Read the methods; confirm the sketch page number |
| Split grammar reference (Wonka et al. 2003) | Reader with access to the paper | Confirm the citation and the rule syntax before writing the house spec |
| Houdini regeneration behaviour | Houdini documentation (not retrieved) | Read the official PDG or attribute docs; add to section 5.2 |
| Whether a name-based UUID for generated splines is allowed | Owner; decision 0063 amendment | Owner decides between v7 (no stable rerun) and a name-based UUID |
| Whether OSM-derived splines count as an adapted ODbL database | Owner with legal advice | Written legal reading before any OSM import |
| Whether shared RNG moves to `opts-types` | Owner, layer decision | Layer decision; then one module with golden tests |
| Whether the game loads a generated native map | Requires a running build and a game run | Not checkable here. M-0181 acceptance 4 needs a screenshot in `docs/dev/ui-checks/` on a machine with the game |

## 9. Follow-ups for other files

| File | Line | Issue |
| :--- | :--- | :--- |
| [architecture.md](../../src/editor/architecture.md) | 137 | Puts generators in `opts-edit::generate`. OPTS-145 and M-0181 say a new L2 crate with no Bevy. The two must agree before code. |
| [content-maps.md](../../src/editor/content-maps.md) | 79 | Refers to "the map-generator research track (M-0038)". M-0038 is "Scrambled-Mesh Completion" (Phase 4, complete). The reference is stale. |
| [architecture.md](../../src/editor/architecture.md) | 137 | Same M-0038 reference as above; stale. |
| [implementation-strategy.md](../../src/editor/implementation-strategy.md) | 76 | Lists "houses, streets, walkways and trees". Rails and grass are missing from the list that OPTS-145 and M-0181 name. |
| [decision 0063](../../decisions/0063-editor-element-ids.md) | Decision 2 | Fixes UUID v7 for new splines. Generated splines need a stable ID on rerun; amendment needed (section 5.3). |
| [CONTRIBUTING.md](../../../CONTRIBUTING.md) | 55 | Lists `opts-model` as L1. Consistent with the code, but a shared RNG cannot live there without a layer decision (section 4). |
| [OPTS-145](../../planning/issues/epics/OPTS-145-epic-editor-procedural-builder-and-asset-library.md) | Scope | Says "a new L2 crate for generation rules". No crate exists yet; the name and layer are open. |
| [M-0181](../../src/roadmap/phase-14/M-0181.md) | Phase A | "Decision on the owning crates" is still open; this note's section 4 and 7 supply the inputs. |

## 10. Sources

| ID | Title | URL | How read | Accessed 2026-12-23 |
| :--- | :--- | :--- | :--- | :--- |
| S1 | Müller et al., Procedural Modeling of Buildings (SIGGRAPH 2006; ACM TOG 25(3)) | https://www.doi.org/10.1145/1141911.1141931 | snippet | 2026-12-23 |
| S2 | Bridson, Fast Poisson Disk Sampling in Arbitrary Dimensions (SIGGRAPH 2007 sketch) | https://www.cs.ubc.ca/~rbridson/docs/bridson-siggraph07-poissondisk.pdf | snippet | 2026-12-23 |
| S3 | The Rust Rand Book: Portability | https://rust-random.github.io/book/portability.html | snippet (fetch failed: host not resolvable in this session) | 2026-12-23 |
| S5 | rand 0.10.1 crate README (docs.rs) | https://docs.rs/crate/rand/0.10.1/source/README.md | snippet | 2026-12-23 |
| S6 | ASAM OpenDRIVE 1.8.0, 9.4 Spiral | https://publications.pages.asam.net/standards/ASAM_OpenDRIVE/ASAM_OpenDRIVE_Specification/1.8.0/specification/09_geometries/09_04_spiral.html | snippet (fetch failed) | 2026-12-23 |
| S7 | ASAM OpenDRIVE 1.8.0, 11.6 Lane geometry | https://publications.pages.asam.net/standards/ASAM_OpenDRIVE/ASAM_OpenDRIVE_Specification/1.8.0/specification/11_lanes/11_06_lane_geometry.html | snippet | 2026-12-23 |
| S8 | BOStrab §15 | https://www.gesetze-im-internet.de/strabbo_1987/__15.html | snippet (fetch failed: host not resolvable) | 2026-12-23 |
| S9 | EBO §6 | https://www.gesetze-im-internet.de/ebo/__6.html | snippet (fetch failed; snippets conflict) | 2026-12-23 |
| S10 | BayEBOA §6 (state version, comparison only) | https://www.gesetze-bayern.de/Content/Rtf/BayEBOA-6?all=False | snippet | 2026-12-23 |
| S11 | Secondary: Wuppertal PDF on footway width | https://svpt.uni-wuppertal.de/fileadmin/bauing/svpt/Publikationen/Verbindlichkeit_Gehwegbreite_mobilogisch.pdf | snippet | 2026-12-23 |
| S12 | Gumin, WaveFunctionCollapse README | https://raw.githubusercontent.com/mxgmn/WaveFunctionCollapse/master/README.md | fetched (curl) | 2026-12-23 |
| S13 | Gumin, WaveFunctionCollapse LICENSE (MIT) | https://raw.githubusercontent.com/mxgmn/WaveFunctionCollapse/master/LICENSE | fetched (curl) | 2026-12-23 |
| S14 | Wikipedia, Straight skeleton | https://en.wikipedia.org/wiki/Straight_skeleton | fetched (wiki raw, curl) | 2026-12-23 |
| S15 | Wikipedia, Houdini (software) | https://en.wikipedia.org/wiki/Houdini_(software) | fetched (wiki raw, curl); no procedural detail | 2026-12-23 |
| S16 | Wikipedia, Open Database License | https://en.wikipedia.org/wiki/Open_Database_License | fetched (wiki raw, curl) | 2026-12-23 |
| S17 | Poly Haven license | https://polyhaven.com/license | snippet (fetch failed: host not resolvable) | 2026-12-23 |
| S18 | Poly Haven FAQ | https://docs.polyhaven.com/en/faq | snippet | 2026-12-23 |
| S19 | ambientCG license | https://docs.ambientcg.com/license | snippet | 2026-12-23 |
| S20 | Kenney support | https://kenney.nl/support | snippet | 2026-12-23 |
| S21 | Unreal Engine API, UPCGGenerateSeedSettings | https://dev.epicgames.com/documentation/unreal-engine/API/Plugins/PCG/UPCGGenerateSeedSettings | snippet | 2026-12-23 |
| S22 | Blender manual, Random Value node | https://docs.blender.org/manual/id/dev/modeling/geometry_nodes/utilities/random_value.html | snippet | 2026-12-23 |

Not retrieved, despite attempts: the ODbL primary page (opendatacommons.org), RFC 9562, the Clothoid Wikipedia article (HTTP 429), the Poisson disk Wikipedia article (empty response), and the EBO and BOStrab official texts (host blocked). No URL in this note was cited from memory.
