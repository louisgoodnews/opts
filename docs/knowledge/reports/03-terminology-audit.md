# 03 Terminology and Docs Audit

| Metadata | Value |
| :--- | :--- |
| **Report** | 03, terminology and docs audit |
| **Branch** | `agent/kb-terms` (from `master`) |
| **Scope** | `docs/src/glossary.md` (82 lines, 9 tables) against the specs, the code and the ISS files |
| **Status** | 🟡 Draft, research only; no glossary edits made in this pass |
| **Date** | 2026-11-27 |

---

## Scope and method

**Read in full:** `docs/src/glossary.md`, `docs/src/adr/0002-clean-room-policy.md` (first, as required), `docs/src/adr/0001-why-bevy-and-rust.md`, `docs/src/adr/0014-data-model-separation.md` (the `opts-core` split), `docs/src/introduction.md`, `docs/src/vision.md` (headers and DDD check), `docs/src/roadmap/README.md` (phase table).

**Read in part (headers, definitional sentences, status lines):** `formats/text/vehicles/osc.md`, `osc-guide.md`, `script-sets.md`, `setvars.md`, `callbacks.md`, `events.md`, `predefined-variables.md`, `varnamelist.md`, `const.md`, `model_cfg.md`, `sound_cfg.md`, `paths_cfg.md`, `passengercabin_cfg.md`, `hof.md`, `bus.md`; `formats/binary/o3d.md`; `formats/text/sco.md`, `sli.md`, `repaints.md`, `misc-types.md`, `fonts.md`, `money.md`, `ticketpacks.md`, `opl.md`, `humans.md`, `timetable.md`, `map/chrono.md`, `map/lists.md`, `map/tiles.md`, `map/timetables.md`, `map/gtfs.md`; `formats/textures.md`, `kennz.md`, `sichtbar.md`, `kyb.md`, `itx.md`, `ipr.md`, `xsli.md`, `html.md`, `off.md`, `dat.md`, `wav.md`; `simulation/lane-kinds.md`; `architecture/coordinates.md`, `osc-runtime.md`, `ai-traffic.md`, `articulation.md`, `chain-assembly.md`; `quality/README.md`; the ISS files (titles and headers of all about 90); the roadmap phase-10 routing line.

**Code checks:** `Cargo.toml` and `crates/*/Cargo.toml` for `nom` and `binrw`; `Cargo.lock` for the same two packages; `impl Plugin` and `impl AssetLoader` across `crates/`; `shortest_route` (`crates/opts-traffic-lanes/src/graph/shortest.rs`); `crates/opts-sim/src/script/` (lexer, compiler, VM); `crates/opts-core/src/lib.rs` (facade, 20 lines); `crates/opts-omsi/src/formats/`; `chrono` in `Cargo.toml`; `bevy_sprite-0.20.1` in the local cargo registry for `SpriteBundle`.

**Term counts** in section 4 are substring `grep -rli` counts over `docs/src` plus `docs/dev`, and over `crates/**/*.rs`. They are noisy: `tile`, `const`, `agent`, `lane` and `chrono` match generic words and Rust crate names. Treat them as orders of magnitude. The OMSI install was not opened; the ADR-0002 clean-room rule applies to this report too, and every fact below comes from the repository.

No build, test or linter was run (docs-only phase).

---

## Errors and stale claims in the current glossary

Entries are in glossary order. "Evidence" gives the file or line that contradicts or overtakes the entry.

| Entry | Problem | Evidence |
| :--- | :--- | :--- |
| **`.osc`** | Says "Parsing this is a future goal". It is not. A lexer, compiler and VM exist in `opts-sim`. The spec is 🟢 Specified. | `docs/src/formats/text/vehicles/osc.md` header (Parser Crate `opts-sim`, Status 🟢); `crates/opts-sim/src/script/lexer.rs` (`tokenize`), `script/compiler/`, `script/vm/`. |
| **`nom`** | "Used for `.sco`, `.sli`, `.hof`." False. No manifest depends on `nom`. The lock file has `nom 8.0.0` only as a transitive dependency of image-related crates. The OMSI parsers are hand-written on `std::io` and `from_le_bytes`. | `Cargo.toml`, `crates/*/Cargo.toml` (no match); `Cargo.lock` line ~4729 (`nom`, reached through `av1-grain`, `tree_magic_mini`); `crates/opts-omsi-binary/src/formats/o3d/chunks.rs` (`from_le_bytes`). ADR-0014 line 139 records that `nom` was declared and unused. |
| **`binrw`** | "Used for parsing `.o3d`." False. `binrw` is in no manifest and not in `Cargo.lock`. The ADR-0001 table still recommends it. | `Cargo.lock` (0 matches); `docs/src/adr/0001-why-bevy-and-rust.md` line 47 (recommendation only); ADR-0014 line 139. The audit note `docs/src/meta/audits/…2026-10-10…md` line 402 cites `binrw 0.13.4` and is out of date. |
| **Z-up** | "Used by OMSI." Contradicted for mesh space: OMSI meshes are Y-up, left-handed, with +Z forward. World/tile axis signs are still open (Q-M01). | `docs/src/architecture/coordinates.md` lines 14–32. |
| **Left-Handed** | "OMSI uses this." True for mesh space only. World-space handedness is open (Q-M01). | `coordinates.md` line 16 (mesh space resolved), line 3 of the overview (world space blocked on Q-M01). |
| **Y-up** | Notes say "coordinates.md *(planned; blocked on mutation tests)*". The file exists at `docs/src/architecture/coordinates.md` (🟡 Draft). Mesh space is resolved by mutation tests T01/T02; only world space is blocked. | `coordinates.md` header and lines 16–24. |
| **Milestone (M-XXXX)** | Notes link path `docs/roadmap/` does not exist. The folder is `docs/src/roadmap/`. | `ls docs/roadmap` fails; roadmap at `docs/src/roadmap/phase-N/M-NNNN.md`. |
| **DDD** | "See [Vision] (vision.md)." The definition is in the introduction, not the vision. | `docs/src/introduction.md` line 63 defines DDD; `docs/src/vision.md` does not contain "driven" as a term. |
| **OMSI** | Expands OMSI as "Omnibus Simulator" and dates it 2011. The project's own docs name the target OMSI 2 "Omnibus Simulator 2" (ADR-0002), and the introduction says "OMSI 2 … released in 2011". The glossary has no OMSI 2 entry, although every format spec is about OMSI 2. | `docs/src/adr/0002-clean-room-policy.md` line 22 ("OMSI 2 (Omnibus Simulator 2)"); `docs/src/introduction.md` line 28. |
| **Workspace** | "A Cargo feature." Wrong. A Cargo workspace is a manifest grouping (`[workspace] members`), not a feature. | Root `Cargo.toml` `[workspace]` with `members = [...]`. |
| **Plugin** | "`opts-bevy` is a Plugin." The crate root has no `Plugin` type. Plugins are per module (`ArticulationPlugin`, `BloomPlugin`, `OptsCameraPlugin`, `ControlPlugin` …). | `crates/opts-bevy/src/lib.rs` has no `Plugin` match; `impl Plugin` in `articulation.rs:44`, `bloom.rs:93`. |
| **Bundle** | Example `SpriteBundle` is pre-0.15 API. Bevy 0.20 (the project's version, root `Cargo.toml` line 262) defines `Sprite` as a component and no `SpriteBundle`. | `bevy_sprite-0.20.1/src/sprite.rs` line 17 (`pub struct Sprite`); no `SpriteBundle` in that crate. |
| **Component** | Examples `Mesh` and `Texture` are assets in Bevy. Components hold handles to them (for example `Mesh3d`). Bevy API, not re-checked in source. | Bevy 0.20 API; also `crates/opts-bevy/src/model.rs:100` (doc comment still says `PbrBundle`). |
| **System** | Example `move_vehicles_system` does not exist in the repository. | `grep -rn "fn move_vehicles" crates` returns nothing. Replace with a real system, e.g. `articulation_system` (`crates/opts-bevy/src/articulation.rs`, cited in `architecture/chain-assembly.md`). |
| **Route** | Defined as "a specific line of public transport (Bus 42)". OMSI calls that a **line**. The project uses **route** for a lane path (`Agent` route, pathfinding `shortest_route`). The IBIS index is line × course. | `architecture/ai-traffic.md` line 265 (`route: VecDeque<LaneId>` as a design target; note `Agent { lane, s, v, command }` at line 128 has no route field yet); `formats/map/timetables.md` and `formats/text/timetable.md` (`.ttl` = line); `formats/text/vehicles/hof.md` (line/course). |
| **Trip** | "A single journey of a vehicle along a route at a specific time." In OMSI a `.ttp` trip file is a template (station pattern and timing profile). A single journey is a **run** inside a line's **tour**. | `formats/text/timetable.md` lines 22–23 (`NN.ttl` = tours of runs; `NN_XYZ.ttp` = stations and timing profiles). |
| **`.hof`** | "… for a specific map." The spec says the hof holds one **bus's** operating data, and one bus model serves many cities by swapping the hof. | `formats/text/vehicles/hof.md` line 17. |
| **`.sco`** | Lists "textures, collision, placement rules". The spec lists meshes and materials, collision, AI/pedestrian/rail traffic paths, traffic-light timing, lights, smoke and particles. "Placement rules" is not in the spec; placement is by tile (`formats/map/tiles.md`). | `formats/text/sco.md` lines 17–24. |
| **`.bus / .cfg`** | Merges two things. `.bus` is the vehicle definition (identity, assets, `[script]` list). `.cfg` is a family of files (`model_cfg`, `paths_cfg`, `passengercabin_cfg`, `sound_cfg`, humans). The model hierarchy belongs to `model_cfg`; scripts are listed in `.bus`. | `formats/text/vehicles/bus.md` header and overview; `model_cfg.md` line 1–8; `paths_cfg.md`, `passengercabin_cfg.md`, `sound_cfg.md` headers. |
| **`.dds`** | Accurate but incomplete. Omits the silent fallback rule: when a `.bmp` is missing, OMSI loads a `.dds` with the same base name (T204, behavioural test). | `formats/textures.md` lines 52–55. |
| **`.o3d`** | Accurate. Could add `.x` (DirectX mesh, the other mesh container, loaded by `XAssetLoader`). | `formats/textures.md`; `coordinates.md` line 16; `crates/opts-bevy/src/loader.rs:71`. |
| **Spline** | "In OMSI, roads are splines with a 2D cross-section profile." Loose. The `.sli` is the profile; the spline is what the editor lays; roads, sidewalks, rails, embankments, fences and bridges are all profiles. `[path]` types split a profile into typed sub-splines. | `formats/text/sli.md` lines 17–20; `simulation/lane-kinds.md` line 1. |
| **Scenery Object** | "Static objects … such as … bus stops." Junctions, traffic lights and rail switches carry timing and paths, so not all are static. | `formats/text/sco.md` line 13 ("junction, bus stop, rail switch, traffic light"). |
| **IBIS** | Expansion "Integrated Board Information System" appears only in the glossary. No spec or code source. "Data is stored in `.hof` files" is partial: IBIS also reads timetable data (`Busstops.cfg`, `.ttp`) and writes string variables. | Repository-wide search: expansion only in `docs/src/glossary.md`. `formats/text/vehicles/hof.md` (IBIS paragraph); `architecture/…` IBIS scripts `act_busstop`, `target_index_int` (OPTS-079 / route docs). |
| **RAPTOR** | "Planned for `opts-sim`." No code (`grep -rli raptor crates` empty). The only mentions are a roadmap example in phase-10 ("e.g., RAPTOR or Dijkstra via `petgraph`") and this glossary. Vehicle routing is Dijkstra by length in `opts-traffic-lanes`. `petgraph` is not referenced by any `.rs` file. | `docs/src/roadmap/phase-10/README.md` line 61; `crates/opts-traffic-lanes/src/graph/shortest.rs` line 8 (`shortest_route`); `ai-traffic.md` line 112. |
| **Deadheading** | Defined; used in one doc line, no code. Candidate for removal or a "not used" flag. | Doc hits 1, crate hits 0. |
| **GTFS** | "A future target." Consistent with `formats/map/gtfs.md` ("Long-term integration target", M-0004 low priority), but the entry does not link to that page. | `formats/map/gtfs.md` header. |
| **Clean-Room Reverse Engineering** | Says "without ever looking at the original proprietary source code". ADR-0002 is broader: no decompiling, no disassembling and no inspecting OMSI's executable or any binary; documentation from black-box observation and public knowledge; provenance logged for every fact. The entry omits the binary rule and the provenance rule. | `docs/src/adr/0002-clean-room-policy.md` lines 22–26 (context), the Forbidden table (decompilation, disassembly), section 3 and section 5 (provenance). |
| **Phase** | Accurate. Phase 2 is closed as a code phase ("code lives in `opts-omsi` since Phase 13; `opts-core` is a re-export facade"). | `docs/src/roadmap/README.md` phase table, Phase 2 row. |

Not errors, but missing from the glossary and needed for the hub: `opts-core` is now a facade (`crates/opts-core/src/lib.rs`, 20 lines; ADR-0014). Format pages still name `opts_core::formats::*` as their parser module. Real parsers live in `opts-omsi`, `opts-omsi-map`, `opts-omsi-scenery`, `opts-omsi-timetable`, `opts-omsi-text`, `opts-omsi-vehicles` and `opts-omsi-binary`.

---

## Broken links

Every relative link in the glossary is listed. Paths are checked against the glossary's own folder, `docs/src/`.

| # | Line | Target as written | Resolves to | Exists? |
| :--- | :--- | :--- | :--- | :--- |
| 1 | 13 | `introduction.md` | `docs/src/introduction.md` | ✅ yes |
| 2 | 14 | `docs/src/adr/` (plain text, not a link) | `docs/src/adr/` | ✅ yes |
| 3 | 16 | `vision.md` | `docs/src/vision.md` | ✅ exists, but **wrong target** (DDD is in `introduction.md`) |
| 4 | 17 | `docs/roadmap/` (plain text, not a link) | `docs/roadmap/` | ❌ **no** (should be `roadmap/`, i.e. `docs/src/roadmap/`) |
| 5 | 18 | `roadmap/README.md` | `docs/src/roadmap/README.md` | ✅ yes |
| 6 | 15, 44 | `ADR-0002`, `ADR-0001` (plain text) | `docs/src/adr/0002-…`, `0001-…` | ✅ yes (no link markup; should link) |
| 7 | 27 | `formats/binary/o3d.md` | `docs/src/formats/binary/o3d.md` | ✅ yes |
| 8 | 28 | `formats/text/sco.md` | `docs/src/formats/text/sco.md` | ✅ yes |
| 9 | 29 | `formats/text/sli.md` | `docs/src/formats/text/sli.md` | ✅ yes |
| 10 | 30 | `formats/text/vehicles/bus.md` | `docs/src/formats/text/vehicles/bus.md` | ✅ yes |
| 11 | 31 | `formats/text/vehicles/hof.md` | `docs/src/formats/text/vehicles/hof.md` | ✅ yes |
| 12 | 32 | `formats/textures.md` | `docs/src/formats/textures.md` | ✅ yes |
| 13 | 33 | `.osc` row has no link | — | Should link `formats/text/vehicles/osc.md` (exists) |
| 14 | 64 | GTFS has no link | — | Should link `formats/map/gtfs.md` (exists) |
| 15 | 81 | `coordinates.md` (plain text, italic) | `docs/src/coordinates.md` | ❌ **no** (file is `docs/src/architecture/coordinates.md`) |
| 16 | 81 | `[roadmap] (roadmap/README.md)` | `docs/src/roadmap/README.md` | ✅ yes |

Anchors: none are used in the glossary, so there are no anchor failures. The file itself is in `SUMMARY.md` line 5.

**Broken: 2 links (rows 4, 15). Wrong target: 1 (row 3). Unlinked but resolvable: 4 (rows 6, 13, 14, and the IBIS and Spline rows that cite specs in prose).**

---

## Undefined terms in use

"Uses" are approximate counts (see method). "Home domain" is one of: OMSI files, vehicles and scripts, maps and traffic, engine and project, transit. Suggested definitions are written for the hub and are checked against the spec named in the row.

| Term | Uses (docs / crates) | Where used (primary) | Suggested definition | Home domain |
| :--- | :--- | :--- | :--- | :--- |
| **Line** (OMSI `.ttl`) | timetable spec, hof, OPTS-079 | `formats/text/timetable.md`, `hof.md` | A numbered bus or tram service. Its `.ttl` file holds its tours. | Transit |
| **Course** | hof, IBIS, OPTS-079 | `hof.md`, `IBIS_LinieKurs`, the IBIS route index `line × 100 + course` | A variant of a line selected for the IBIS display. Two-digit codes with the line number form the route code. | Transit |
| **Tour** / **Run** | timetable (11,168 tours, 291,253 runs) | `formats/text/timetable.md` | A tour is a list of runs in a `.ttl`. A run is one timed execution of a trip. | Transit |
| **Trip** (`.ttp`) | timetable | `timetable.md`, `ai-traffic.md` | The station pattern and timing profile that a run follows. A template, not one journey. | Transit |
| **Busstop** | 50 / 50 | `sco.md` (`[busstop]` objects), `Busstops.cfg`, M-0101 | A scenery object where passengers board, and the station record in `Busstops.cfg`. | Maps and traffic |
| **Path** (OMSI `[path]`, types 0–3) | lane-kinds, sli, sco | `simulation/lane-kinds.md` | A typed sub-spline of a profile: 0 road, 1 pedestrian, 2 rail, 3 aircraft. | Maps and traffic |
| **Lane** (OPTS) | 110 / 327 | `ai-traffic.md`, `opts-traffic-lanes` (`LaneGraph`, `LaneId`) | An OPTS traffic-graph edge built from OMSI paths; agents move along lanes. | Maps and traffic |
| **Tile** (map tile) | 213 / 523 (generic word) | `formats/map/tiles.md` | A 300 m × 300 m square listed in `global.cfg`, with terrain, water, lightmap and path companions. | Maps and traffic |
| **Terrain** (`.map.terrain`) | 120 / 160 | `formats/map/tiles.md` | The per-tile height grid (60 cells per side, binary). | Maps and traffic |
| **Chrono** (overlay) | 82 / 126 (includes the Rust `chrono` crate, 32 files) | `formats/map/chrono.md`, `lists.md`, `timetables.md` | A dated overlay on a map that changes timetables, tiles, AI lists and passenger density from a start date. | Maps and traffic |
| **Ailist** (`ailists.cfg`) | 49 / 40 | `ai-traffic.md`, `formats/map/lists.md` | Per-map list of AI vehicle groups (`[aigroup_2]`) with weights. | Maps and traffic |
| **`unsched_vehgroups.txt`** / **`unsched_trafficdens.txt`** | 13 / 12 | `ai-traffic.md` line 28–29 | Per-map default density class per AI group, and density-over-time curves per group. | Maps and traffic |
| **Traffic density rule** (`[rule] trafficdensity`) | 21 / 25 | `ai-traffic.md` line 99, 137 | A path rule whose flag sets local AI density. Value 0 means never spawn. | Maps and traffic |
| **Agent** (simulated AI) | 269 / 107 (includes AI-session docs) | `ai-traffic.md` line 128 (`Agent { lane, s, v, command }`) | An AI road user moving along a lane in the kinematic mode. Not to be confused with a coding agent. | Maps and traffic |
| **IDM** (Intelligent Driver Model) | 28 / 44 | `ai-traffic.md`, `ai-traffic-kinematics.md`, `opts-car-following` | The car-following law used for AI vehicles (Treiber, Hennecke, Helbing 2000). | Engine and project |
| **Kinematic mode** / **dynamic mode** | ai-traffic | `ai-traffic.md` line 241 | Kinematic: AI moves on lanes with no physics. Dynamic: scripted, physics-driven (M-0049 steps 4–7, not built). | Maps and traffic |
| **Script set** | 44 / 9 | `formats/text/vehicles/script-sets.md`, `bus-script-integration.md` (D1) | The set of up to a few dozen `.osc` files of one vehicle, listed in `.bus` `[script]`, one per subsystem. | Vehicles and scripts |
| **`.osc` main script** | osc | `osc.md` line 20 | The script that owns `{init}` and `{frame}` and calls the others through macros (e.g. `MAN_GN92_main.osc`). | Vehicles and scripts |
| **Callback** `(M.V.Name)` | 73 / 59 | `formats/text/vehicles/callbacks.md` | An engine service a script calls; arguments are pushed on the stack before the call and results pushed after. | Vehicles and scripts |
| **Predefined variable** | 42 / 27 | `formats/text/vehicles/predefined-variables.md` | A variable the engine provides to scripts per object class; lists in `program/`. | Vehicles and scripts |
| **Varnamelist** (`*_varlist.txt`, `*_stringvarlist.txt`) | 52 / 24 | `formats/text/vehicles/varnamelist.md` | The declared names of a vehicle's script variables. Names only, no types or values. | Vehicles and scripts |
| **Trigger** `{trigger:name}` | events | `formats/text/vehicles/events.md` | An input that enters a script (keys, mouse hot-spots, the engine). | Vehicles and scripts |
| **Event** `(T.L.name)` | 25 / 25 | `formats/text/vehicles/events.md` | An output a script raises for sound or announcements. Triggers and events share one name table. | Vehicles and scripts |
| **Const** (`[const]`, `[newcurve]`, `[pnt]`) | 180 / 915 (generic word) | `formats/text/vehicles/const.md` | A constant file of tuning values that scripts read but never write. | Vehicles and scripts |
| **Model cfg** (`model.cfg`) | 53 / 33 | `formats/text/vehicles/model_cfg.md` | The rendering manifest of a vehicle: geometry, materials, animation, lights. | Vehicles and scripts |
| **Sound cfg** (`sound.cfg`) | 34 / 20 | `formats/text/vehicles/sound_cfg.md` | Every sound a vehicle emits, with the rules for when, where and how loud. | Vehicles and scripts |
| **Paths cfg** / **passenger cabin cfg** | 33 / 11; 45 / 28 | `paths_cfg.md`, `passengercabin_cfg.md` | The passenger path graph (pathpoints and pathlinks) and the seat and standing positions of a cabin. | Vehicles and scripts |
| **Setvar** | 51 / 131 | `formats/text/vehicles/setvars.md` | A script variable that a repaint sets at spawn to switch equipment (display type, door style, language). | Vehicles and scripts |
| **Repaint** | 98 / 146 | `formats/text/repaints.md` | A livery or equipment variant of one mesh set, selected from `.cti` files. | Vehicles and scripts |
| **`[CTC]` / `[CTCTexture]` / `.cti`** | 24 / 32 | `repaints.md`, `misc-types.md`, `off.md` | `[CTC]` is a repaint switch in `model.cfg` or `.sco` that names a texture folder. `[CTCTexture]` names a slot that the repaint fills. `.cti` is the repaint preset file. Expansion of CTC is not documented. | Vehicles and scripts |
| **`.off`** | 3 / 0 | `formats/off.md` | A `.cti` file switched off by renaming. | OMSI files |
| **Consist** | 124 / 130 | `architecture/bus-script-integration.md` (D1), `articulation.md` | The whole articulated vehicle the player drives, as a list of segments and their coupling points. | Vehicles and scripts |
| **Trailer / segment / coupling point** | trailer 80 / 126; articulation 71 / 47 | `architecture/articulation.md`, `bus.md` (`[couple_back]`, `[coupling_back]`, `[coupling_front]`) | A segment is a `.bus` unit with its own model and axles. The leader names the next unit with `[couple_back]`. Coupling points coincide when assembled. | Vehicles and scripts |
| **Hum** (`.hum`) | humans 64 / 46 | `formats/text/humans.md` | A pedestrian, passenger or driver configuration manifest: model link and body profile. | OMSI files |
| **Ticket pack** (`.otp`) | ticketpack 36 / 26 | `formats/text/ticketpacks.md` | Ticket types, prices, ticket meshes and voices for one map and era. | Transit |
| **Money pack** | money 68 / 38 | `formats/text/money.md` | Coin and note definitions (value and model) for the cash desk. | Transit |
| **TTData** (`.ttl`, `.ttp`, `.ttr`, `Busstops.cfg`, `StnLinks.cfg`) | timetable 129 / 163 | `formats/text/timetable.md`, `formats/map/timetables.md` | The timetable file set of a map: lines, trips, tracks, stops and links. | Transit |
| **Font** (`.oft`) | fonts 61 / 104 | `formats/text/fonts.md` | A bitmap font: one `.oft` plus bitmaps, used for displays and signs. | OMSI files |
| **`.opl`** (OMSI plug-in declaration) | opl 61 / 87 | `formats/text/opl.md` | A text file that declares the variables a native OMSI plug-in adds to the script system. Only `GPM` is installed. | OMSI files |
| **`.x`** (DirectX mesh) | 11 / 36 (generic) | `coordinates.md`, `crates/opts-bevy/src/loader.rs:71` | A DirectX mesh container, the second mesh format after `.o3d`. Mesh space is left-handed, Y-up. | OMSI files |
| **Coordinate frames**: mesh space, world space, engine space | coordinates.md | `architecture/coordinates.md` | Mesh space: `.o3d`/`.x`, left-handed Y-up, metres. World/tile space: tile grid in metres, axis signs open (Q-M01). Engine space: Bevy, right-handed Y-up. | Engine and project |
| **`.dds` fallback** | textures.md | `formats/textures.md` | When a `.bmp` is missing OMSI loads a `.dds` of the same base name; other extensions are not in the chain. | OMSI files |
| **`.kennz`, `.sichtbar`, `.kyb`, `.itx`, `.ipr`, `.xsli`, `.html`, `.dat`, `.wav`** | 10–53 each | `formats/*.md` (stubs; `wav.md` is complete) | Small OMSI or editor files: plate records, visibility twins of `.sli`, key names, remote textures and their dates, a spline-editor project, tutorial pages, the star table, RIFF audio. Each page is a stub unless marked otherwise. | OMSI files |
| **Q-ID** (`Q-OSC-003`, `Q-M01`, `Q-AI01`, …) | Q-ART 82, Q-M 75, Q-AI 53, Q-SB 44, Q-TX 37, Q-OSC 25 | `formats/*`, `architecture/*` | An open question in a spec, numbered by prefix. Its status is in the spec page, not a central list. | Engine and project |
| **OPTS-NNN** | about 90 files in `docs/planning/issues/` | `docs/planning/issues/` | An issue file with severity, milestone and status. Used for bugs, gaps and epics. | Engine and project |
| **M-NNNN** | 169 milestone files | `docs/src/roadmap/phase-N/M-NNNN.md` | A milestone (four digits). The glossary already has this entry, but the link is broken (section 3). | Engine and project |
| **R-NN** (field report) | field-report-2026-10-13 (R-01…R-43) | `docs/src/quality/field-report-2026-10-13.md` | An item from the project lead's hands-on report, traced to a milestone. | Engine and project |
| **Evidence tags** ([C], [H], [S], [K], [M], [R], 📚, 🌐, ❓) | 35 [C], 26 [H], 8 [S], 5 [K], 5 [M] | format and architecture pages | Provenance markers: [C] counted over the corpus, [H] seen in files, [S] spec, [K] code, [M] measured with repository tools, [R] field report, 📚 community wiki (facts only), 🌐 external literature, ❓ unverified. | Engine and project |
| **Status markers** (🟢, 🟡, ✅, ❌, [x], [~], [ ]) | every spec, ADR and roadmap | `formats/*` (🟢 Specified / 🟡 Draft), ADR (✅ Accepted), roadmap (checkbox + 🟡 In Progress), ISS (plain words) | Different vocabularies per file type. See section 6. | Engine and project |
| **Content Issue Registry** / **Mesh Issue Registry** | quality folder | `docs/src/quality/content-issue-registry.md` (generated) | The generated log of content warnings and mesh irregularities from the corpus; the discovery log required by ADR-0002 section 3. | Engine and project |
| **Crate names** `opts-*`, `opts-core` (facade) | 90+ crates | `Cargo.toml`, `crates/*`, ADR-0003, ADR-0014 | `opts-core` is a 20-line facade kept for old paths. Real parsers are in `opts-omsi*`. | Engine and project |

---

## Conflicting definitions

| # | Term | Definition A | Definition B | Evidence | Suggested resolution |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | **Route** | Glossary: a line of public transport (Bus 42). | Code and design: a lane path (`LaneId` sequence; `shortest_route`). OMSI: line, with course for IBIS. | glossary line 65; `ai-traffic.md` 112, 265; `hof.md`. | Keep **Line** and **Course** as OMSI terms. Make **Route** the lane path, with an alias note. |
| 2 | **Trip** | Glossary: one journey of a vehicle at a time. | Timetable spec: a template (`.ttp`); a journey is a run in a tour. | glossary line 66; `formats/text/timetable.md` 22–23. | Split into **Trip** (template), **Run** (instance), **Tour** (sequence of runs). |
| 3 | **OMSI** | Glossary: "Omnibus Simulator", older game, 2011. | ADR-0002: OMSI 2 is "Omnibus Simulator 2". Introduction: OMSI 2 released 2011. | glossary line 26; ADR-0002 line 8; introduction line 28. | Entry **OMSI 2** (the target game, expansion per ADR-0002, date per introduction); **OMSI** (the series) as an alias. The expansion "Omnibus Simulator" for OMSI 1 should be verified. |
| 4 | **Handedness and up axis** | Glossary: Z-up "used by OMSI". | Coordinate spec: OMSI mesh space is Y-up, left-handed; world axes open. | glossary line 80; `coordinates.md`. | Z-up entry: remove or mark "not established for OMSI". |
| 5 | **Event** | OMSI: an output of a script (`(T.L.name)`), consumed by sound and announcements. | Bevy/OPTS: a Bevy `Event` message (D6, "events as messages"). | `formats/text/vehicles/events.md`; `architecture/event-system.md`; `bus-script-integration.md` D6. | Qualify both: **OMSI event** and **Bevy event**. |
| 6 | **Plugin** | Glossary: a Bevy plugin (`opts-bevy` is one). | OMSI: a native plug-in (`plugins/`, `.opl` file, `GPM.dll`). | glossary line 49; `formats/text/opl.md`. | Qualify: **Bevy plugin** and **OMSI plug-in**. |
| 7 | **Agent** | AI road user moving along a lane (`ai-traffic.md`). | Coding or AI-session agent in `docs/dev/`, ADRs and the agent docs (≈ 269 doc hits). | `ai-traffic.md` 128; `docs/dev/` agent notes. | In the hub, **Agent (simulation)** for road users; never use bare "agent" for a coding session. |
| 8 | **chrono** | OMSI dated overlay on a map. | Rust `chrono` crate (time stamps, 32 files, `Cargo.toml` line 283). | `formats/map/chrono.md`; `Cargo.toml`. | Homonym note on the Chrono entry. |
| 9 | **Depot** | Glossary: a facility where vehicles are stored. | `.hof`: "Depot (Hof)", the bus's operating data. Lists: "depot groups" are AI groups. | glossary line 71; `hof.md` title and line 13; `lists.md`. | Keep **Depot** (facility), **Hof** (file, German for yard or depot), and note the homonyms. |
| 10 | **Parser crate** | Format specs: `opts-core`, `opts_core::formats::*` (`osc` included, in `script-sets.md`). | Real code: `opts-omsi*`; `opts-core` is a facade. `osc.md` says "there is no `opts_core::formats::osc`". | `script-sets.md` header; `osc.md` line 9; `crates/opts-core/src/lib.rs`; ADR-0014. | Update the parser-crate rows of all format pages. Not a glossary entry, but the hub should cite the real crate. |
| 11 | **Status markers** | Format pages: 🟢 Specified, 🟡 Draft. | ISS: plain words ("open"); roadmap: `[x]`, `[~]`, 🟡 In Progress; ADRs: ✅ Accepted. | section 4 rows; `OPTS-073` header; roadmap README. | Define one scale for the hub (section 6). |
| 12 | **Spline** | Glossary: a curve used to define paths. | OMSI: the `.sli` profile is extruded along a spline; a path is a typed sub-spline. | glossary line 35; `sli.md`; `lane-kinds.md`. | One **Spline** entry with the editor meaning, and **Profile** and **Path** as the OMSI terms. |
| 13 | **Lane** vs **path** | Code: lane is the traffic-graph unit (`LaneGraph`). | OMSI: `[path]` is the file unit; one path may become several lanes. | `lane-kinds.md`; `ai-traffic.md`. | Document the mapping (one path, one lane key, by tile). |
| 14 | **IBIS expansion** | Glossary: "Integrated Board Information System". | No source in the repository. The German original is not recorded. | Search: glossary only. | Open question. |

---

## Recommended entry format for the hub

One entry per term, as a block in a table row or a `###` heading. The fields below are mandatory unless marked optional.

| Field | Content | Why |
| :--- | :--- | :--- |
| **Term** | Canonical name. Original German or OMSI spelling in backticks if any (`Hof`, `[CTC]`, `.ttl`). | Makes the file names searchable. |
| **Kind** | One of: format, file-name pattern, script construct, OMSI concept, Bevy concept, OPTS concept, project process, abbreviation. | Separates OMSI file words from OPTS code words, which the audit found mixed. |
| **Domain** | One of the five homes used here. | Lets the four writers split the glossary without overlap. |
| **Definition** | One sentence, at most 25 words, in our own words. | Matches the glossary's existing style and is easy to check. |
| **Spec** | Relative link to the spec section that defines it, with a `#anchor` when one exists. Use `-` if none. | Every definition has a checkable source (ADR-0002 section 5). |
| **Code home** | Crate and module path, e.g. `opts-omsi-map` / `formats::map::lists`, or `-`. | Would have caught the `nom`, `binrw`, `Plugin` and `move_vehicles_system` errors. |
| **Evidence** | Tag from the spec convention: [C], [H], [S], [K], [M], [R], 📚, 🌐, ❓. | Shows which facts are measured and which are guesses. |
| **Status** | 🟢 Specified, 🟡 Draft, 🔴 Not specified, or ⚪ Not used in code. One scale for the hub. | Replaces the current silent "future goal" wording. |
| **Aliases** | Other names, including German and abbreviations. | Resolves Route/Line and Hof/Depot. |
| **Not to be confused with** | Homonyms (Plugin, Event, Agent, chrono, Spline). Optional but required when a homonym exists. | Four of the conflicts in section 5 would be caught here. |
| **Verified** | Date the entry was last checked against spec and code, e.g. `2026-11-27`. | Stale claims (`.osc`, `Y-up`, `RAPTOR`) carry no date today. |
| **Related** | Links to related entries, optional. | Helps the reader move between files and sim docs. |

Rules that go with the format:

1. A definition may not say "future goal" or "planned" without a link to the roadmap milestone or ISS file that carries it.
2. A code home must be a real path. Writers check it with `ls` or `grep` before committing.
3. A "Not established" definition is allowed when a spec says the fact is open (Q-IDs), so the glossary does not guess.
4. Status markers follow the format pages (🟢 / 🟡). ISS and ADR status words are kept in their own files and not copied.

---

## Open questions

1. **IBIS expansion.** "Integrated Board Information System" has no source in the repo. Needs a public source (permitted under ADR-0002 section 1, public documentation) or the project lead.
2. **CTC.** The expansion of `[CTC]` is not in any spec. Repaints spec uses it as a name only.
3. **OMSI name.** Is "Omnibus Simulator" the expansion of OMSI 1 only? The repository says OMSI 2 is "Omnibus Simulator 2" but does not expand the series. Needs a public source.
4. **World-space handedness and up axis** (Q-M01). Until this is closed the Z-up and left-handed entries cannot be final.
5. **Route as a field.** `Agent` has no route field yet (`ai-traffic.md` 128 vs 265). The glossary should describe the lane path as a design target until the field lands.
6. **Bevy API claims** (Mesh and Texture as assets; `SpriteBundle` removed). Checked against `bevy_sprite-0.20.1` for `SpriteBundle` only. The `Mesh`/`Texture` point is the Bevy 0.20 API and was not re-checked in source.
7. **Plugin at crate root.** Only `crates/opts-bevy/src/lib.rs` was checked. If a root plugin is registered elsewhere (for example in `opts-game`), the Plugin entry needs a different note.
8. **Term counts** are substring counts, not word counts. A precise count needs `grep -w` or a tokenizer. Not run here (docs-only pass, low value compared to the findings).
9. **The `.osc` parser's completeness.** The spec is 🟢, the VM and lexer exist, and Q-OSC-003 is open for string operators. The glossary should say "parser and VM exist; semantics of string operators open (Q-OSC-003)", and this report did not check whether the parser covers the whole corpus.

---

## Terms this report introduces

- **Line** — a numbered bus or tram service; its `.ttl` file holds its tours.
- **Course** — a variant of a line selected on the IBIS display; the route code is line × 100 + course.
- **Tour** — a list of runs in a `.ttl` file.
- **Run** — one timed execution of a trip inside a tour.
- **Trip (`.ttp`)** — the station pattern and timing profile of a run; a template, not one journey.
- **Busstop** — a scenery object where passengers board, and its station record in `Busstops.cfg`.
- **Path (OMSI)** — a typed sub-spline of a profile (0 road, 1 pedestrian, 2 rail, 3 aircraft).
- **Lane (OPTS)** — a traffic-graph unit built from OMSI paths, held by `LaneGraph`.
- **Tile** — a 300 m map square listed in `global.cfg`.
- **Terrain (`.map.terrain`)** — the per-tile height grid, 60 cells per side.
- **Chrono (overlay)** — a dated overlay that changes timetables, tiles, AI lists and density.
- **Ailist** — the per-map list of AI vehicle groups with weights.
- **Unsched vehgroups / trafficdens** — per-map default density class and density-over-time curves per AI group.
- **Traffic density rule** — a path rule whose flag sets local AI density; 0 means never.
- **Agent (simulation)** — an AI road user on a lane; not a coding agent.
- **IDM** — the Intelligent Driver Model, the car-following law of AI vehicles.
- **Kinematic mode / dynamic mode** — AI moves on lanes without physics, or with scripted physics (not built).
- **Script set** — the `.osc` files of one vehicle, one per subsystem, listed in `.bus` `[script]`.
- **Main script** — the `.osc` file that owns `{init}` and `{frame}`.
- **Callback** — an engine service a script calls as `(M.V.Name)`, arguments on the stack.
- **Predefined variable** — a variable the engine provides per object class, from `program/`.
- **Varnamelist** — the declared script-variable names of a vehicle; no types or values.
- **Trigger** — an input into a script, written `{trigger:name}`.
- **Event (OMSI)** — an output of a script, written `(T.L.name)`, consumed by sound and announcements.
- **Const file** — tuning values read by scripts and never written.
- **Model cfg** — the rendering manifest of a vehicle.
- **Sound cfg** — the sounds of a vehicle and the rules for them.
- **Paths cfg / passenger cabin cfg** — the passenger path graph and the seat layout.
- **Setvar** — a script variable a repaint sets at spawn to switch equipment.
- **Repaint** — a livery or equipment variant of one mesh set.
- **CTC / CTCTexture / `.cti`** — a repaint switch, its texture slot, and the repaint preset file.
- **`.off`** — a `.cti` file switched off by renaming.
- **Consist** — the whole articulated vehicle the player drives.
- **Segment / coupling point** — a unit of an articulated vehicle, and the points where units join.
- **Hum (`.hum`)** — a pedestrian, passenger or driver configuration manifest.
- **Ticket pack (`.otp`)** — ticket types, prices, meshes and voices for one map and era.
- **Money pack** — the coin and note definitions for the cash desk.
- **TTData** — the timetable file set of a map.
- **Font (`.oft`)** — a bitmap font for displays and signs.
- **`.opl`** — the file that declares the variables of an OMSI native plug-in.
- **`.x`** — the DirectX mesh container, the second mesh format.
- **Mesh space / world space / engine space** — the three coordinate frames of the pipeline.
- **`.dds` fallback** — the silent replacement of a missing `.bmp` by a `.dds` of the same name.
- **Small OMSI files** (`.kennz`, `.sichtbar`, `.kyb`, `.itx`, `.ipr`, `.xsli`, `.html`, `.dat`, `.wav`) — each a short description in its format page; most are stubs.
- **Q-ID** — an open question in a spec, numbered by prefix (Q-OSC-003, Q-M01).
- **OPTS-NNN** — an issue file in `docs/planning/issues/`.
- **M-NNNN** — a milestone file, four digits.
- **R-NN** — an item of the field report of 2026-10-13.
- **Evidence tag** — the provenance marker of a fact: [C], [H], [S], [K], [M], [R], 📚, 🌐, ❓.
- **Status marker** — the 🟢 / 🟡 / ✅ marks of a page; one scale is proposed for the hub.
- **Content Issue Registry** — the generated log of content warnings from the corpus.
- **`opts-core` facade** — the 20-line crate that keeps old `opts_core::` paths working.
- **OMSI 2** — the target game; expansion "Omnibus Simulator 2" per ADR-0002.

