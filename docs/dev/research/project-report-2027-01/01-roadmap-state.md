# Project report 01: roadmap state

| Metadata | Value |
| :--- | :--- |
| **Snapshot** | `origin/master` at `df9593de` (worktree `agent/report-roadmap`), read on 2027-01-01 (UTC) |
| **Scope** | [`ROADMAP.md`](../../../../ROADMAP.md), the phase pages `docs/src/roadmap/phase-*/README.md`, and every milestone file `docs/src/roadmap/phase-*/M-*.md` |

Counting method: a script read the metadata row `| **Status** |` of all 205 milestone files and put each status into one class by its leading marker (🟢 / ✅ / "Done" / "Implemented" = done; 🟡 / 🚧 / 🔄 / "Partly" / "First slice" = in progress; 📝 / ⏳ = planned; ⏸ / ⛔ = deferred or obsolete). The class is a reading of the first words, not a field of the files, so one or two rows could sit in a neighbouring class. Cross-checks are in section 5. Scripts live in the scratch folder `/home/user/opts-scratch-logs/report/` and are not committed.

## 1. Summary

- **205 milestone files** exist in 25 phase folders: 99 done, 69 in progress, 34 planned, 3 deferred or obsolete. **106 are open** (in progress, planned, or deferred).
- **Complete by their own status:** Phases 0, 2, 3 and 15. Phase 13 is partly delivered (7 of 8 files done; M-0177 open). Phase 999 is continuous.
- **Largest open load:** Phase 4 (`opts-sim` & `opts-game`, 17 open of 33) and Phase 20 (performance, 16 open of 18).
- **Zero milestones done:** Phases 6, 7, 12, 14, 18, 19, 21 and 22 (0 done, but Phases 6, 7, 12 and 18 have work in progress or a first slice).
- **Release path:** Phase 7 (`v0.1.0-alpha`) has no done milestone. Its release milestone M-0036 and CI matrix M-0034 have no milestone file at all. Phase 7 is the only phase that names a release; "first playable" is not defined anywhere in the repository (inferred set in section 3).
- **Dates and owners are mostly empty:** 100 of 106 open files have no target date; 5 have a passed one (M-0024, M-0025, M-0027, M-0045, M-0046). 168 of 205 files have `Owner` = "Pending Assignment".
- **Five milestone IDs are named in the roadmap but have no file:** M-0030, M-0031, M-0033, M-0034, M-0036.
- **Nine inconsistencies** between `ROADMAP.md`, phase pages and milestone files (section 5). Most are stale status text in `phase-10`, `phase-16`, `phase-20` and `phase-5` pages.
- **Gates on the 106 open rows** (flags from the status and dependency text, section 4): 68 name an owner decision, approval or acceptance; 24 name data or corpus evidence; 16 need an in-game or game-run check; 21 cite an issue; 21 carry none of these flags.

## 2. Phase table

Counts are milestone files per phase folder (`docs/src/roadmap/phase-N/M-*.md`). "Open" = in progress + planned + deferred/obsolete. The ROADMAP status column is shortened; the full text is in `ROADMAP.md` (row "The Phases").

| Phase | Name | Status (ROADMAP.md row, short) | Files | Done | In progress | Planned | Other | Open |
| :--- | :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | Foundation & Documentation Infrastructure | 🟢 complete | 1 | 1 | 0 | 0 | 0 | 0 |
| 1 | OMSI Format Specification | 🟡 nearly complete, 11 of 12 milestones | 12 | 11 | 1 | 0 | 0 | 1 |
| 2 | `opts-core` Implementation | 🟢 complete | 5 | 5 | 0 | 0 | 0 | 0 |
| 3 | `opts-bevy` Integration | 🟢 complete | 4 | 4 | 0 | 0 | 0 | 0 |
| 4 | `opts-sim` & `opts-game` | 🟡 in progress, 16 of 33 done | 33 | 16 | 16 | 1 | 0 | 17 |
| 5 | Tooling, Performance & Optimization | 🟡 in progress | 17 | 12 | 4 | 1 | 0 | 5 |
| 6 | Modding Ecosystem & Community Content | 🟡 in progress (M-0032, M-0051) | 5 | 0 | 2 | 3 | 0 | 5 |
| 7 | Release & Cross-Platform Distribution | 🟡 started (key rebinding, mouse driving) | 3 | 0 | 2 | 1 | 0 | 3 |
| 8 | Visual Quality & Realism | 🟡 first stage reviewed | 6 | 1 | 5 | 0 | 0 | 5 |
| 9 | User Interface & Experience | 🟡 design approved, implementation in progress | 14 | 9 | 5 | 0 | 0 | 5 |
| 10 | Sessions, World Completeness & Vehicle Dynamics | 🟡 in progress (ROADMAP) / 📝 planned (page header, stale) | 12 | 7 | 2 | 0 | 3 | 5 |
| 11 | Advanced Systems, Realism & Continuous Improvement | 🟡 approved 2026-10-20, in progress | 12 | 7 | 5 | 0 | 0 | 5 |
| 12 | Visual Fidelity & Advanced Physics | 🟡 approved 2026-10-20 | 7 | 0 | 6 | 1 | 0 | 7 |
| 13 | Crate Architecture: Legacy vs. Native Separation | 🟡 partly delivered | 8 | 7 | 1 | 0 | 0 | 1 |
| 14 | Vehicle Overrides & Visual Editor | 📝 proposed, design first | 4 | 0 | 0 | 4 | 0 | 4 |
| 15 | AI-Optimized Code Structure & Pre-Commit Enforcement | 🟢 complete | 5 | 5 | 0 | 0 | 0 | 0 |
| 16 | Feature parity with OMSI: bus operation | 🟡 in progress | 8 | 2 | 6 | 0 | 0 | 6 |
| 17 | Feature parity: world, traffic and vehicle systems | 📝 proposed (4 in progress) | 5 | 1 | 4 | 0 | 0 | 4 |
| 18 | Feature research backlog | 📝 proposed; M-0170 started | 10 | 0 | 1 | 9 | 0 | 10 |
| 19 | Template Alignment (standard crates) | 📝 proposed | 1 | 0 | 0 | 1 | 0 | 1 |
| 20 | Performance and machine utilisation | 🟡 in progress | 18 | 2 | 6 | 10 | 0 | 16 |
| 21 | Content authoring tooling | 📝 proposed, research only | 2 | 0 | 0 | 2 | 0 | 2 |
| 22 | OPTS scripting language and built-in editor | 📝 proposed, research first | 1 | 0 | 0 | 1 | 0 | 1 |
| 23 | VBL Compatibility | 🟡 active | 7 | 4 | 3 | 0 | 0 | 3 |
| 999 | Refactoring Taskforce (continuous) | ♾️ continuous | 5 | 5 | 0 | 0 | 0 | 0 |
| **Total** | | | **205** | **99** | **69** | **34** | **3** | **106** |

Phase-level notes:
- **Phase 4** README lists 16 done and 17 open (`docs/src/roadmap/phase-4/README.md`, "Done" and "Open" sections). The file count is 33 (16 done, 16 in progress, 1 planned). M-0095 has a file in this folder but is missing from the phase-4 section of `ROADMAP.md`.
- **Phase 6, 7** have milestones that are named but have no file (M-0031, M-0033 in phase 6; M-0034, M-0036 in phase 7). Their counts above do not include them.
- **Phase 20** has 18 files (M-0183 to M-0200): 2 done (M-0183, M-0185), 6 in progress, 10 planned. M-0183 is listed as in progress on the phase page (section 5, item 4).
- **Phase 999** ran one cycle (M-0125 to M-0129, all done 2026-10-19); cycle 2 not started (`ROADMAP.md`, phase 999 row).

## 3. Phases needed for a first playable release (inferred)

**Nothing in the repository defines "first playable".** The only release named is `v0.1.0-alpha`, in the Phase 7 row of `ROADMAP.md` (line 22) and its milestone M-0036 (`docs/src/roadmap/phase-7/README.md`, line 15; no milestone file). The set below is **inferred** from the phase goals and the open items, not stated by the owner.

**Inferred must-have for an alpha that loads a map and drives a bus with passengers:**

| Phase | Why it is needed (inferred) | Open milestones that carry it |
| :--- | :--- | :--- |
| 4 `opts-sim` & `opts-game` | the game binary; the phase goal is "the game binary" (`docs/src/roadmap/phase-4/README.md`, line 3) | M-0024 tile streaming (High, target 2026-11-01 passed), M-0097 script physics (Critical), M-0141 driver's workplace (High), M-0101 doors, passengers, tickets (High), M-0049 AI traffic (High), M-0045 in-game check, M-0102 sound events, M-0103 AI near player |
| 5 Tooling | scenery load verification and roadmap adherence are High | M-0054 (High), M-0074 (High), M-0029 (LOD, Medium) |
| 7 Release | the alpha is the release; key and mouse controls exist only as first slices | M-0142 (rebinding), M-0143 (mouse driving), M-0035 (End-User Documentation, planned), M-0034 and M-0036 (no file) |
| 9 User Interface | shell, settings and HUD are how a player starts and plays | M-0061 UI foundations (High), M-0062 app shell (High), M-0063 settings, M-0064 HUD, M-0065 accessibility and validation |
| 16 Bus operation | the player-facing bus tasks of OMSI parity (stops, cash, timetable) | M-0152 free-drive boarding (High), M-0153, M-0154, M-0156 cash desk, M-0157 breakdowns, M-0158 depot |
| 10 Sessions | only open items are water and content; sessions and save are done | M-0067 water (High), M-0090 content fidelity (High) |
| 1 Specs | maintainer review closes the format spec | M-0004 (review open) |

**Inferred not needed for alpha:** Phases 14 (visual editor), 17 and 18 (feature backlog; most not approved to start), 19 (template alignment), 21 and 22 (content tooling and scripting language research), 23 (VBL compatibility), and the performance work of Phase 20. Phases 8 and 12 (visuals, physics) are not needed for the alpha as far as the texts show, but M-0060 and M-0057 are High and the project lead has said the looks are too weak (`docs/src/roadmap/phase-8/README.md`, status line). Treat this as a question for the owner.

## 4. Open milestones and their gates

The table lists the 106 open milestone files. "Gate flags" come from the status and dependency text: **owner** = the text names an owner decision, approval, acceptance or sign-off; **data** = corpus, census or measurement evidence; **game-run** = an in-game or game-run check; **ISS** = it cites an issue. "Dependencies" are the `Dependencies` row of each file, links removed. Owner field is "Pending Assignment" for most rows (section 5).

Gate counts over the 106 open rows (counted from the table below with a script; one row can carry several flags):
- **owner**: 68 rows. Most of Phase 18 (M-0165 to M-0174), the Phase 20 owner questions Q1 to Q10, Phase 16 rows M-0152 and M-0157, Phase 12 rows M-0122 to M-0124 and M-0175.
- **data**: 24 rows (corpus census, measurement or data evidence).
- **game-run**: 16 rows (M-0045, M-0050, M-0101, M-0103, M-0152 to M-0154, M-0157, M-0158, M-0170 and others).
- **ISS**: 21 rows that cite an issue number.
- **none**: 21 rows with no flag; their dependency is another milestone or an ADR.

Three rows are decisions, not work: M-0079 (deferred by the project lead), M-0104 (obsolete), M-0138 (deferred). They are kept in the table because the phase pages still list them as open.


### 4a. Open milestone table (106 rows)

| ID | Phase | Status | Priority | Title | Gate flags | Dependencies (abridged) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| [M-0004](../../../src/roadmap/phase-1/M-0004.md) | phase-1 | in progress | P1 | Transit Data Specifications | - | M-0000 |
| [M-0024](../../../src/roadmap/phase-4/M-0024.md) | phase-4 | in progress | High/Crit | OMSI Map Tile Grid & Chunk Streaming Engine | game-run | M-0015, M-0018, M-0020, M-0023 |
| [M-0025](../../../src/roadmap/phase-4/M-0025.md) | phase-4 | in progress | High | Terrain Heightmap & Water Surface Mesh Generation | game-run,ISS | M-0015, M-0019, M-0020, M-0024 |
| [M-0027](../../../src/roadmap/phase-4/M-0027.md) | phase-4 | in progress | High | Vehicle & Environmental Spatial Audio Simulation | - | M-0014, M-0019, M-0020, M-0023 |
| [M-0045](../../../src/roadmap/phase-4/M-0045.md) | phase-4 | in progress | High | Script-Driven Vehicle Animation, Lights and Doors | game-run | M-0026 (core and passive bridge done) |
| [M-0046](../../../src/roadmap/phase-4/M-0046.md) | phase-4 | planned | Medium | World Loader in `opts-bevy`, Free of the Game Crate | owner | M-0024, M-0040 |
| [M-0049](../../../src/roadmap/phase-4/M-0049.md) | phase-4 | in progress | High | AI Road Traffic | owner | M-0026 (script VM, done), M-0045 (script bridge, mostly done), M-0024/M-0025 (tile streaming, terrain) |
| [M-0050](../../../src/roadmap/phase-4/M-0050.md) | phase-4 | in progress | High | Pedestrians | game-run,ISS | M-0026 (rig and `.hum` loader), [M-0049] (traffic signals, for crossings) |
| [M-0053](../../../src/roadmap/phase-4/M-0053.md) | phase-4 | in progress | Medium | Articulated Vehicle Completion | data,ISS | [Design: Articulation Physics] (available); the standalone consist-mass task (in progress, see Related Tasks);… |
| [M-0097](../../../src/roadmap/phase-4/M-0097.md) | phase-4 | in progress | High/Crit | Script Physics Contract: Torque, Brakes and Wheels | - | M-0096, M-0053 (for articulated consists) |
| [M-0100](../../../src/roadmap/phase-4/M-0100.md) | phase-4 | in progress | High | Script Textures: Canvas, Fonts and the `ST*` API | owner,data | M-0096 (M-0099 for content) |
| [M-0101](../../../src/roadmap/phase-4/M-0101.md) | phase-4 | in progress | High | Doors, Passengers, Tickets and Cash | owner,ISS | M-0096, M-0098, M-0099 |
| [M-0102](../../../src/roadmap/phase-4/M-0102.md) | phase-4 | in progress | Medium | Sound Events and Force Feedback | owner | M-0096, M-0027 |
| [M-0103](../../../src/roadmap/phase-4/M-0103.md) | phase-4 | in progress | Medium | AI Scripts Near the Player | owner,data,game-run,ISS | M-0095, M-0097 |
| [M-0105](../../../src/roadmap/phase-4/M-0105.md) | phase-4 | in progress | Medium | Course Geometry and Path Recognition | owner | [M-0099] (timetable model and the selected course; steps 1-3 below can start without it), [M-0071] (mini map, … |
| [M-0139](../../../src/roadmap/phase-4/M-0139.md) | phase-4 | in progress | High | Sounds of Scenery Objects and Splines | data | [M-0027] (the sound engine, implemented 2026-10-20: [audio-system]) |
| [M-0140](../../../src/roadmap/phase-4/M-0140.md) | phase-4 | in progress | High | Sounds of AI Traffic | - | [M-0027] (the sound engine, implemented 2026-10-20: [audio-system]) , [M-0139] (the content path), [M-0049] (A… |
| [M-0141](../../../src/roadmap/phase-4/M-0141.md) | phase-4 | in progress | High/Crit | Vehicle Controls and Systems: the Driver's Workplace Works | data | [M-0045] (keys and hot-spot triggers, done), [M-0096] (script rig, input table), [M-0097] (the scripts drive t… |
| [M-0029](../../../src/roadmap/phase-5/M-0029.md) | phase-5 | in progress | High | Dynamic LOD, Frustum Culling & Occlusion Systems | owner,data | [M-0028] |
| [M-0048](../../../src/roadmap/phase-5/M-0048.md) | phase-5 | planned | Medium | DLSS Upscaling | - | [M-0047] |
| [M-0054](../../../src/roadmap/phase-5/M-0054.md) | phase-5 | in progress | High/Crit | Scenery Object Load Verification | data | Phase C needs a scenery-script runtime (open question Q-SB-11; M-0026 covers vehicles only). Phase B shares th… |
| [M-0074](../../../src/roadmap/phase-5/M-0074.md) | phase-5 | in progress | High/Crit | Roadmap Adherence and Expansion | owner | [M-0052] (commit gate), [dev prompts] |
| [M-0081](../../../src/roadmap/phase-5/M-0081.md) | phase-5 | in progress | High | `opts-hardware`: Privacy-Respecting Hardware Capability Probe | - | [M-0063] (capabilities resource, settings `available`); [M-0080]; [M-0048] (DLSS capability); [performance pro… |
| [M-0032](../../../src/roadmap/phase-6/M-0032.md) | phase-6 | in progress | Medium | Repaints & Liveries | owner | `.cti`/`[CTC]` specification ([repaints.md]), M-0046 (world loader extraction) |
| [M-0051](../../../src/roadmap/phase-6/M-0051.md) | phase-6 | in progress | High | Editor Mode | owner | M-0031…M-0033, [M-0043], [M-0046], [M-0047] |
| [M-0055](../../../src/roadmap/phase-6/M-0055.md) | phase-6 | planned | High | `opts-script_editor` — specification model and script generator | owner |  |
| [M-0056](../../../src/roadmap/phase-6/M-0056.md) | phase-6 | planned | High | `opts-visual_script_editor` — visual editor for vehicle script sets | owner,ISS |  |
| [M-0092](../../../src/roadmap/phase-6/M-0092.md) | phase-6 | planned | High | `opts-script_engine` — the script runtime as a crate | - |  |
| [M-0035](../../../src/roadmap/phase-7/M-0035.md) | phase-7 | planned | High | End-User Documentation & Control Configuration UI | - | [M-0063] (settings page and registry) |
| [M-0142](../../../src/roadmap/phase-7/M-0142.md) | phase-7 | in progress | High | Rebind Every Key, Hints That Follow the Binding, Reset to Defaults | - | [M-0063] (settings page and registry, done), [M-0045] (vehicle keys, done) |
| [M-0143](../../../src/roadmap/phase-7/M-0143.md) | phase-7 | in progress | High | Driving with the Mouse | - | [M-0045] (vehicle input), [M-0141] (cockpit mouse controls) |
| [M-0057](../../../src/roadmap/phase-8/M-0057.md) | phase-8 | in progress | High/Crit | Texture Filtering and Measurement Harness | owner,data,game-run | — |
| [M-0058](../../../src/roadmap/phase-8/M-0058.md) | phase-8 | in progress | High/Crit | Mipmaps: Generation, Derived Cache and the 2-Minute Budget | owner | [M-0057] (sampler, harness) |
| [M-0059](../../../src/roadmap/phase-8/M-0059.md) | phase-8 | in progress | High | Foliage and Cutout Coverage | data | [M-0058] (mip generation with coverage mode) |
| [M-0060](../../../src/roadmap/phase-8/M-0060.md) | phase-8 | in progress | High/Crit | Realistic Colour and Looks | owner | [M-0057] (metrics tool) |
| [M-0091](../../../src/roadmap/phase-8/M-0091.md) | phase-8 | in progress | High | Shadow Quality and Realism | owner | [Phase 8] looks and calibration ([M-0060]); [M-0082]; [M-0085] |
| [M-0061](../../../src/roadmap/phase-9/M-0061.md) | phase-9 | in progress | High/Crit | UI Foundations | owner | — (continues the Bevy 0.20 `Interaction` follow-up of [M-0047]) |
| [M-0062](../../../src/roadmap/phase-9/M-0062.md) | phase-9 | in progress | High/Crit | App Shell and Flow | owner | [M-0061] |
| [M-0063](../../../src/roadmap/phase-9/M-0063.md) | phase-9 | in progress | High | Settings System | - | [M-0061]; overlaps [M-0035] (settings UI) which this milestone absorbs |
| [M-0064](../../../src/roadmap/phase-9/M-0064.md) | phase-9 | in progress | High | HUD and In-Game UI | owner,data | [M-0061], [M-0062] (pause overlay) |
| [M-0065](../../../src/roadmap/phase-9/M-0065.md) | phase-9 | in progress | High | Accessibility, Localisation and Validation | - | [M-0061] to [M-0064] |
| [M-0067](../../../src/roadmap/phase-10/M-0067.md) | phase-10 | in progress | High/Crit | Water Rendering | data,game-run | [Map tiles]; [M-0024]; Phase 8 looks |
| [M-0079](../../../src/roadmap/phase-10/M-0079.md) | phase-10 | deferred/obsolete | Medium | UV Decoder Fleet Validation and `validate-uvs` | owner | [M-0066] (mesh fidelity: its UV findings reuse this decoder); the [UV decoder design]; task prompt `docs/dev/t… |
| [M-0090](../../../src/roadmap/phase-10/M-0090.md) | phase-10 | in progress | High/Crit | Content Fidelity Pass: Pedestrians, Traffic Cars, Parked Cars, Hamburg… | owner | [M-0087] (scene trace: which mesh is where); [M-0066] and the mesh issue registry (`docs/src/quality/mesh-issu… |
| [M-0104](../../../src/roadmap/phase-10/M-0104.md) | phase-10 | deferred/obsolete | Medium | UV Decoder Texture Evidence | owner | [M-0079] (deferred; its fleet report is the acceptance instrument for Phase 3 but is not required for Phase 1)… |
| [M-0138](../../../src/roadmap/phase-10/M-0138.md) | phase-10 | deferred/obsolete | High/Crit | BRT C2 Full Fix | owner,data | [M-0066] (mesh fidelity, R-09), [M-0087] (scene trace), [M-0045] (script-driven animation), the [mesh issue re… |
| [M-0111](../../../src/roadmap/phase-11/M-0111.md) | phase-11 | in progress | High | AI Traffic Depth: Obstacles, Lane Changes, Traffic Lights | owner,data | [M-0049], [M-0095] (baseline, merged); the 2026-10 kinematics and lane-change work |
| [M-0114](../../../src/roadmap/phase-11/M-0114.md) | phase-11 | in progress | Medium | Hybrid Tile and Object Streaming by Player Speed | - | [Streaming coordinates] (Phase C, merged); [map streaming]; [M-0088] (no blocking work on the main thread) |
| [M-0115](../../../src/roadmap/phase-11/M-0115.md) | phase-11 | in progress | Medium | Tunnel Detection and Spatial Zones | owner,ISS | [M-0118] (event system, for zone enter/leave events); lighting system (rooms, 2026-10); streaming ([streaming … |
| [M-0117](../../../src/roadmap/phase-11/M-0117.md) | phase-11 | in progress | Medium | Weather Effects on Driving and Exhaust Visibility | data | [M-0073] (vehicle dynamics: tyres, brakes, per-axle loads); [Weather] / `Wetness`; [M-0116] optional (real wea… |
| [M-0118](../../../src/roadmap/phase-11/M-0118.md) | phase-11 | in progress | High | OMSI Event System Research and Consolidation Strategy | data | M-0096 (script host, merged or in progress per the board); [M-0102] and [M-0098] consume the result |
| [M-0120](../../../src/roadmap/phase-12/M-0120.md) | phase-12 | in progress | Medium | Material Overlays and Light Maps | game-run | [M-0045] (script-driven lights and overlays; its in-game screenshot check is open) |
| [M-0121](../../../src/roadmap/phase-12/M-0121.md) | phase-12 | in progress | Medium | Wetness and Snow on Vehicles and Scenery | ISS | [M-0120] (overlay path for rain on glass); merged weather rendering ([weather]); [M-0045] |
| [M-0122](../../../src/roadmap/phase-12/M-0122.md) | phase-12 | in progress | High | Graphics Overhaul | owner,data | Phase 8: [M-0057], [M-0058], [M-0059], [M-0060], [M-0091] (split below); [LightQuality ladder and governor]; r… |
| [M-0123](../../../src/roadmap/phase-12/M-0123.md) | phase-12 | in progress | Medium | Fuel and Battery State | owner,data | [M-0069] (session save registry, merged); [M-0096] (script host); [M-0063] (settings registry); engine model i… |
| [M-0124](../../../src/roadmap/phase-12/M-0124.md) | phase-12 | in progress | Medium | Passenger Load Physics | owner,data,ISS | [M-0073] (mass, axles, suspension; planned); [M-0101] (doors, passengers; not started); [M-0069] (save) |
| [M-0175](../../../src/roadmap/phase-12/M-0175.md) | phase-12 | in progress | High | Glass Ignores Ambient Occlusion | owner,ISS | [M-0122] (the `graphics.ao` setting, `opts-ambient-occlusion`, on branch `agent/m0122-aa-rebased`, not yet on … |
| [M-0176](../../../src/roadmap/phase-12/M-0176.md) | phase-12 | planned | Medium | Glass Shades With Its Own Normal on All Vehicles and Scenery | - | [M-0175] (the glass copy and the normal override, on master); [M-0122] (the AO setting) |
| [M-0177](../../../src/roadmap/phase-13/M-0177.md) | phase-13 | in progress | High | Migrate `opts-bevy` off the `opts-core` OMSI facade | owner | [M-0134] (`opts-model` and the importer exist); the owner of `opts-bevy` and the Bevy asset loaders |
| [M-0135](../../../src/roadmap/phase-14/M-0135.md) | phase-14 | planned | High | Vehicle Profile Design: Override Schema, Validation and Editor Archite… | owner | [M-0131] (where the profile schema lives: `opts-model` after Phase 13, `opts-core` before); the vehicle format… |
| [M-0136](../../../src/roadmap/phase-14/M-0136.md) | phase-14 | planned | High | Vehicle Profile Schema, Loader and Validation | owner | [M-0135] |
| [M-0137](../../../src/roadmap/phase-14/M-0137.md) | phase-14 | planned | High | In-Game Visual Mesh Editor | - | [M-0136]; the Bevy picking and gizmo availability recorded in M-0135 |
| [M-0181](../../../src/roadmap/phase-14/M-0181.md) | phase-14 | planned | Medium | Editor Builder Tool and Asset Library | ISS | [M-0051] Editor Mode (not implemented); [M-0137] for the in-editor selection and gizmo pattern |
| [M-0152](../../../src/roadmap/phase-16/M-0152.md) | phase-16 | in progress | High | Free-Drive Boarding Rule | owner,game-run,ISS | [M-0101] (boarding and destinations, first slice); [M-0099] (timetable runs) |
| [M-0153](../../../src/roadmap/phase-16/M-0153.md) | phase-16 | in progress | Medium | Stop Request and Stop-Door Interlocks | game-run | [M-0101]; [M-0093] (stop callbacks) |
| [M-0154](../../../src/roadmap/phase-16/M-0154.md) | phase-16 | in progress | Medium | Alighting on the Real Stop Sequence | game-run | [M-0099] (stop sequence); [M-0101]; [M-0152] |
| [M-0156](../../../src/roadmap/phase-16/M-0156.md) | phase-16 | in progress | Medium | Cash Desk and Change | - | [M-0101] (cash desk open item); [M-0164] (help rows) |
| [M-0157](../../../src/roadmap/phase-16/M-0157.md) | phase-16 | in progress | Medium | Breakdowns, Failures and Repair | owner,game-run | Owner decision; [M-0118] (OMSI event system); [M-0097] (script physics contract) |
| [M-0158](../../../src/roadmap/phase-16/M-0158.md) | phase-16 | in progress | Medium | Depot Wash and Tanking | owner,data,game-run | [M-0123] (fuel); [M-0120] (dirt and wash overlay); depot zones in `opts-bevy/src/route/depot.rs` |
| [M-0161](../../../src/roadmap/phase-17/M-0161.md) | phase-17 | in progress | Medium | Rail Control Scheme | owner,game-run | [M-0098] (consist script state); [M-0141] (road scheme, first slice); [M-0164] (help rows) |
| [M-0162](../../../src/roadmap/phase-17/M-0162.md) | phase-17 | in progress | Medium | Overhead Line and Pantograph Input | owner,data | [M-0098] (consist power); owner decision on trolleybus scope |
| [M-0163](../../../src/roadmap/phase-17/M-0163.md) | phase-17 | in progress | Medium | Cabin Climate: Auxiliary Heater and HVAC | - | [M-0141] (driver's workplace) |
| [M-0164](../../../src/roadmap/phase-17/M-0164.md) | phase-17 | in progress | High | Help Controls Table Complete and Reverse-Checked | owner,game-run | [M-0064] and [M-0142] (help and rebinding) |
| [M-0165](../../../src/roadmap/phase-18/M-0165.md) | phase-18 | planned | not set | ABS and ASR Driver Aids | owner | [M-0073] (per-axle brakes and wheel model); [M-0097] (script physics contract, if it carries the aids) |
| [M-0166](../../../src/roadmap/phase-18/M-0166.md) | phase-18 | planned | not set | TrackIR Head Tracking | owner | [M-0063] (settings page and registry); [M-0168] (driver's desk and device interface, designed together) |
| [M-0167](../../../src/roadmap/phase-18/M-0167.md) | phase-18 | planned | not set | Career and Progression | owner | [M-0156] (cash desk and change: one money model); [M-0101] (passengers, tickets and cash, first slice) |
| [M-0168](../../../src/roadmap/phase-18/M-0168.md) | phase-18 | planned | not set | Driver's Desk Hardware Interface | owner | [M-0142] (registry of actions); [M-0035] (gamepad and wheel device work, which this milestone does not repeat)… |
| [M-0169](../../../src/roadmap/phase-18/M-0169.md) | phase-18 | planned | not set | Vehicle Component Swaps: Displays, On-Board Computers, Ticket Printers | owner | [M-0135] (vehicle profile override design, which this milestone builds on and does not change); [M-0156] (tick… |
| [M-0170](../../../src/roadmap/phase-18/M-0170.md) | phase-18 | in progress | not set | Stop-Dependent Fares and Fare Computation | owner,data,game-run | [M-0156] (cash desk and change: the money model, which this milestone uses and does not change); [M-0099] (rou… |
| [M-0171](../../../src/roadmap/phase-18/M-0171.md) | phase-18 | planned | not set | Collision Response: Passengers, Police and Ambulance | owner,ISS | The first collision version ([collisions], 2026-10-12); [M-0101] (doors, passengers, tickets); [M-0124] (passe… |
| [M-0172](../../../src/roadmap/phase-18/M-0172.md) | phase-18 | planned | not set | Scenario Editor: Scenarios, Challenges and Scoring | owner,data | [M-0051] (editor mode); the editor scope in [editor README]; [M-0101] (timetables, passengers and tickets, the… |
| [M-0173](../../../src/roadmap/phase-18/M-0173.md) | phase-18 | planned | not set | Roaming Emergency and Service Vehicles | owner | [M-0049] (AI road traffic, which already spawns the map's groups); [M-0111] (traffic depth, the `TrafficPriori… |
| [M-0174](../../../src/roadmap/phase-18/M-0174.md) | phase-18 | planned | not set | UI Alignment and Spacing Consistency | owner | [M-0142] (the key chips follow the bindings); [M-0065] (the contrast audit that the Settings labels must keep) |
| [M-0182](../../../src/roadmap/phase-19/M-0182.md) | phase-19 | planned | Medium | Standard Crates: cli, logging, debugging | owner,ISS | [Phase 15] (line and function limits); the template in `local/agentic-starter-for-rust-main` |
| [M-0184](../../../src/roadmap/phase-20/M-0184.md) | phase-20 | in progress | High | Determinism rules for order and float paths | owner,ISS | M-0183 (the bit-equality test uses the traffic bench). |
| [M-0186](../../../src/roadmap/phase-20/M-0186.md) | phase-20 | in progress | High | Tile spawn budget | owner,data,ISS | M-0183 (spike measurement), C4 crate decision M-0199 (ADR 0068) or the owner's choice to extend `opts-stream-b… |
| [M-0187](../../../src/roadmap/phase-20/M-0187.md) | phase-20 | in progress | High | Mirror-camera cost | owner,data,ISS | M-0183 (same map and camera pose for `render.stats`). Owner decision Q1 and Q10 before any ladder change. |
| [M-0188](../../../src/roadmap/phase-20/M-0188.md) | phase-20 | in progress | High | Tile coordinator and load path | owner | M-0183 (cold and warm load protocol); C2 (ADR 0066, M-0197) for the N5 index; owner decision Q7. |
| [M-0189](../../../src/roadmap/phase-20/M-0189.md) | phase-20 | in progress | Medium | Static merging and instancing | owner,ISS | M-0183 (instancing bench on an idle machine); M-0193 (derived store for merged meshes); owner decision Q4. |
| [M-0190](../../../src/roadmap/phase-20/M-0190.md) | phase-20 | planned | Medium | Ground composition off the frame thread | owner | M-0183 (compose bench); M-0191 (scratch buffers); C5 (ADR 0069, M-0200) for SIMD; owner decision Q3 for `unsaf… |
| [M-0191](../../../src/roadmap/phase-20/M-0191.md) | phase-20 | planned | Medium | Allocation and scratch buffers | - | M-0183 (allocation counts need the bench); M-0185 for the traffic step. |
| [M-0192](../../../src/roadmap/phase-20/M-0192.md) | phase-20 | planned | Low | Zero-copy read path for OMSI tiles and meshes | owner | M-0183 (parser benches); C2 (ADR 0066, M-0197); owner decision Q3. |
| [M-0193](../../../src/roadmap/phase-20/M-0193.md) | phase-20 | in progress | Medium | Content-addressed derived-data store | owner | M-0183 (warm and cold ratio); C3 (ADR 0067, M-0198); owner decision Q8. |
| [M-0194](../../../src/roadmap/phase-20/M-0194.md) | phase-20 | planned | Low | Script-tape compilation | - | M-0184 (determinism of script state); clean-room rules (CLAUDE.md §8). |
| [M-0195](../../../src/roadmap/phase-20/M-0195.md) | phase-20 | planned | Medium | Arc-length lookup tables for lanes | - | M-0185 (the bench and the obstacle pass numbers); C1 (ADR 0065, M-0196). |
| [M-0196](../../../src/roadmap/phase-20/M-0196.md) | phase-20 | planned | Medium | New crate C1: opts-spatial-lanes | owner | ADR 0065 accepted; M-0185 and M-0195 numbers; owner decision Q5. N9 (per-class collision grids) is researched … |
| [M-0197](../../../src/roadmap/phase-20/M-0197.md) | phase-20 | planned | Low | New crate C2: opts-omsi-view | owner | ADR 0066 accepted; M-0192 numbers; owner decision Q3. |
| [M-0198](../../../src/roadmap/phase-20/M-0198.md) | phase-20 | planned | Medium | New crate C3: opts-derived | owner | ADR 0067 accepted; M-0193 numbers; owner decision Q8. |
| [M-0199](../../../src/roadmap/phase-20/M-0199.md) | phase-20 | planned | High | New crate C4: opts-frame-ledger | owner | ADR 0068 accepted, or the owner's choice to extend `opts-stream-budget`; M-0186 numbers; owner decision Q2. |
| [M-0200](../../../src/roadmap/phase-20/M-0200.md) | phase-20 | planned | Medium | New crate C5: opts-simd-math | owner | ADR 0069 accepted; M-0184 (determinism and the scalar reference); owner decision Q3. |
| [M-0201](../../../src/roadmap/phase-21/M-0201.md) | phase-21 | planned | Medium | Blender agent toolkit for OPTS content: research and strategy | owner,ISS | ADR-0002 (clean-room policy) for every asset and format rule; the local PR lifecycle (`scripts/prflow/`) for t… |
| [M-0210](../../../src/roadmap/phase-21/M-0210.md) | phase-21 | planned | Low | Vehicles and complex objects from pictures | owner | [M-0201] (Blender agent toolkit) for export and checks; [M-0208] and [M-0209] (Anima) for scripting; ADR-0002 … |
| [M-0202](../../../src/roadmap/phase-22/M-0202.md) | phase-22 | planned | Medium | OPTS scripting language and editor: research and strategy | owner,ISS | ADR-0002 (clean-room): the language is designed by OPTS and does not reuse OMSI's script syntax or text; the v… |
| [M-0207](../../../src/roadmap/phase-23/M-0207.md) | phase-23 | in progress | Medium | Native Content Pack & VBL Scripting Strategy | - | [M-0202], [M-0203], [M-0204], [M-0205], [M-0206] |
| [M-0208](../../../src/roadmap/phase-23/M-0208.md) | phase-23 | in progress | Medium | Anima, the OPTS Content Language | owner | [M-0202], [M-0207] |
| [M-0209](../../../src/roadmap/phase-23/M-0209.md) | phase-23 | in progress | Medium | Anima Front End: Parser and Type Checker | owner,ISS | [M-0208] (specification part 1) |

## 5. Inconsistencies between ROADMAP.md, phase pages and milestone files

Each item cites the files that disagree. In each item the milestone file is the later record unless the item says otherwise.

1. **Phase 10 page header is stale.** `docs/src/roadmap/phase-10/README.md`, line 5: "📝 Planned 2026-10-13 ... no milestone started". The same page lists 7 done milestones, and `ROADMAP.md` (Phase 10 row) says 🟡 in progress. Files: 7 done, 2 in progress, 3 deferred or obsolete.
2. **Phase 10 bullets contradict the milestone files.** The page lists M-0104 as "✅ Approved 2026-10-14"; `docs/src/roadmap/phase-10/M-0104.md` (line 7) says "⛔ Obsolete since 2026-10-16", and `ROADMAP.md` says obsolete. The page lists M-0138 as "📝 Requested"; `phase-10/M-0138.md` says "⏸ Deferred" and `ROADMAP.md` says deferred.
3. **Phase 16: M-0159 shown as in progress in two places, complete in two others.** `ROADMAP.md` line 31 (Phase 16 row) and `docs/src/roadmap/phase-16/README.md`, line 5, list M-0159 as in progress. `ROADMAP.md` line 534 and `docs/src/roadmap/phase-16/README.md` line 60 show it as `[x]`, closed 2026-12-21, and `phase-16/M-0159.md` says "✅ Complete (2026-12-21)". The in-game check moved to OPTS-196.
4. **Phase 20: M-0183 shown as in progress, but its file is complete.** `ROADMAP.md` line 597 (phase status) and `docs/src/roadmap/phase-20/README.md`, line 5, say M-0183 is in progress. `ROADMAP.md` line 599 and `docs/src/roadmap/phase-20/M-0183.md` say "✅ Complete (2026-12-21)".
5. **Phase 5: M-0029 shown as planned on the page header.** `docs/src/roadmap/phase-5/README.md` line 12 lists M-0029 as "⏳ Planned" in the milestone list; line 20 of the same page says "🟡" and `phase-5/M-0029.md` says "🟡 In progress since 2026-11-05".
6. **Phase 11 and Phase 12 page headers say "⏳ Planned", the roadmap says approved and in progress.** `docs/src/roadmap/phase-11/README.md` and `phase-12/README.md`, line 5: "⏳ Planned 2026-10-18; approved ... 2026-10-20". `ROADMAP.md` rows for both say 🟡 approved, in progress (7 and 6 milestones in progress, respectively).
7. **Named milestones without a file.** M-0030 (`ROADMAP.md` line 241; `docs/src/roadmap/phase-5/README.md` line 13), M-0031 and M-0033 (`docs/src/roadmap/phase-6/README.md` lines 11, 17; `ROADMAP.md` lines 284, 292), M-0034 and M-0036 (`docs/src/roadmap/phase-7/README.md` lines 11, 15; `ROADMAP.md` lines 302, 311). These have no `M-*.md` file, so they have no status row, owner or target date. The phase-5 row "[ ]" contains an `[x]` sub-item for `opts inspect`, so its state is partly done with no file record.
8. **Milestones placed in the wrong section of `ROADMAP.md`.** M-0095 has a file in `phase-4/` and a Done entry on the phase-4 page, but no mention in the phase-4 section of `ROADMAP.md`. M-0087 has a file in `phase-5/` but `ROADMAP.md` line 690 lists it under the "Deferred Cleanup" section, not Phase 5.
9. **Format page count is out of date.** `ROADMAP.md` (Phase 1 status, status sync 2026-10-25) lists 20 pages as 🟢 Specified, and `texture-cfg` is in that list. `docs/src/formats/text/texture-cfg.md` line 10 now says "🟡 Draft (set 2026-12-31, down from 🟢 Specified)". A grep of the `Status` row in `docs/src/formats/` finds 19 pages with 🟢 Specified, which matches the 20 minus `texture-cfg`. The ROADMAP figures (20 and 23 drafts) are therefore one change behind. The draft count was not recomputed because a grep of the status rows also hits hub and addendum pages.

Additional observations (not counted as inconsistencies):
- **M-0169 status vs phase page.** `docs/src/roadmap/phase-18/M-0169.md` says "📝 Approved 2026-11-25 by the owner" (scope), while `ROADMAP.md` Phase 18 row says the other nine milestones are "not approved to start". Both are true in different senses; the wording needs one meaning.
- **M-0201 and M-0202 research status vs phase row.** `phase-21/M-0201.md` and `phase-22/M-0202.md` say "Research and strategy complete ... the owner accepted the strategy", while the phase rows say "📝 proposed".
- **Owner and target fields are not maintained.** 168 of 205 milestone files say `Owner: Pending Assignment`; 100 of 106 open files have no target date (`Target Date` row empty). Five open files have a target date that has passed (M-0024 2026-11-01, M-0025 2026-11-15, M-0027 2026-11-30, M-0045 2026-12-05, M-0046 2026-12-12).
- **Generated book copy.** `docs/src/roadmap/README.md` matches `ROADMAP.md` line for line (692 lines each) after link paths are normalised; the only other difference is the header note. Checked with a script.

## 6. What was not checked

- No milestone body text, acceptance criteria or issue files under `docs/planning/` were read; only the metadata row, the phase pages and `ROADMAP.md`.
- The ROADMAP checkbox counts (259 `[x]`, 134 `[ ]`, 75 `[~]` across the whole file) were counted with grep and are not reconciled with the milestone files, which use a different unit.
- No build, test or gate result is implied by any status in this report.
