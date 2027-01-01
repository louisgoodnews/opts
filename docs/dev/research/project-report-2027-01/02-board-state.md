# Project report 2027-01 — part 2: board state

Scope: the hand-written board [`docs/planning/BOARD.md`](../../../planning/BOARD.md) (1,127 lines) read at `origin/master` `df9593de`, branch `agent/report-board`. Line numbers in this file are line numbers of that BOARD.md. Cross-checks used the repository's own tools, read-only: `scripts/planning/board_status.py report|check`, `scripts/roadmap_audit.py --check`, and `git cat-file` for cited hashes. Nothing was edited except this file. Items marked **(inferred)** are my reading, not a tool output.

## 1. Summary

1. BOARD.md holds **478 checkbox cards**: 254 `[x]`, 135 `[~]`, 89 `[ ]`. That leaves **224 cards not done**, 198 of them in the active sections and 26 in Recently Done or Deferred Cleanup.
2. Priority of the 224 open cards: 🔴 13, 🟠 61, 🟡 125, 🟢 25.
3. **In Progress holds 17 `[~]` cards** against the board's WIP target of ≤ 1 (health table, line ~855; that table says 18 as of 2026-12-24).
4. Largest open themes (inferred grouping, section 3): content and maps 46, vehicles and simulation 46, performance and streaming 36, scripting language and editor 26, UI/input/accessibility 24, rendering and weather 18.
5. Phase 20 (performance, proposed 2026-12-11) is 30 cards in Backlog: 14 `[ ]`, 10 `[~]`, 6 `[x]`. The research backlog is another 32.
6. Status of the own-card checks is good: `board_status.py check` exits 0 with 5 contradictions, all listed in `docs/planning/board-status-known.txt`. `roadmap_audit.py --check` exits 0; its findings are all explained in `docs/dev/roadmap-audit-known.txt`.
7. **Blind spot:** 77 cards write their marker in backticks (`` - `[ ]` ``, for example lines 139–158, 516–539, 703–749). Neither checker reads that form: `board_status.py` matches only the bracket form, and `roadmap_audit.py` H01 only `- [x]`. Of the 57 backtick `[x]` cards, 40 have no commit hash that git resolves.
8. **Misfiled:** 22 open cards sit in Recently Done (9 `[ ]`, 13 `[~]`), 4 in Deferred Cleanup are open (as the health table says), and 7 `[x]` cards sit in open sections (In Progress, Ready, Backlog).
9. **Unresolved references:** 6 cards cite commit hashes that do not resolve in this clone; 19 cited ISS numbers have no file under `docs/planning/issues/`; a few cited paths are gone (section 5).
10. Waiting on the owner or on game data: 22 cards need an owner decision, and 32 wait on an in-game run, a screenshot, a measurement or an owner machine (section 4).

## 2. Counts per section

Counts come from a parser over BOARD.md (`- [` and `` - `[` `` forms; the Definition sections and Rule headings have no cards). Sub-items: none are indented in this file. The Backlog block is split by its `####` subsections; its own cards come first.

| Section | Subsection (#### heading) | [ ] | [~] | [x] | Total |
|---|---|--:|--:|--:|--:|
| 🚧 In Progress | — | 0 | 17 | 2 | 19 |
| 👀 Review | — | 5 | 15 | 0 | 20 |
| ⏭️ Ready | — | 3 | 2 | 2 | 7 |
| 📚 Backlog | — | 7 | 15 | 3 | 25 |
| 📚 Backlog | Issue epics without a milestone (owner decisions 2026-11-27; milestone | 0 | 13 | 0 | 13 |
| 📚 Backlog | Issue register 2026-11-18 (minor and structural; [register](../audit/i | 1 | 2 | 2 | 5 |
| 📚 Backlog | M-0152–M-0159 — Phase 16: Feature parity with OMSI: bus operation (pro | 0 | 1 | 0 | 1 |
| 📚 Backlog | M-0160–M-0164 — Phase 17: Feature parity: world, traffic and vehicle s | 0 | 3 | 1 | 4 |
| 📚 Backlog | Paused or partly done (moved here by the board audit 2026-10-25) | 4 | 8 | 0 | 12 |
| 📚 Backlog | Open milestones without work items yet (added by the roadmap audit 202 | 6 | 8 | 0 | 14 |
| 📚 Backlog | M-0052 — Repository Hosting, CI Activation & Commit Gate | 0 | 0 | 1 | 1 |
| 📚 Backlog | M-0061–M-0065 — Phase 9: User Interface & Experience (design approved  | 5 | 2 | 0 | 7 |
| 📚 Backlog | Field report 2026-10-13 — Phase 10 and related (planned, from the proj | 0 | 4 | 8 | 12 |
| 📚 Backlog | M-0079 — UV Decoder Fleet Validation (deferred by the project lead 202 | 0 | 0 | 4 | 4 |
| 📚 Backlog | M-0057–M-0060, M-0091 — Phase 8: Visual Quality & Realism (decided 202 | 3 | 2 | 0 | 5 |
| 📚 Backlog | M-0053 — Articulated Vehicle Completion (🟡 in progress; the trailer-fr | 1 | 1 | 2 | 4 |
| 📚 Backlog | M-0024 — OMSI Map Tile Grid & Chunk Streaming (`opts-game`, `opts-bevy | 0 | 2 | 1 | 3 |
| 📚 Backlog | M-0025 — Terrain Heightmap & Water Mesh Generation (`opts-core`, `opts | 0 | 2 | 3 | 5 |
| 📚 Backlog | M-0027 — Vehicle & Environmental Spatial Audio Simulation (`opts-bevy` | 0 | 1 | 2 | 3 |
| 📚 Backlog | M-0046 — World Loader Extraction (with M-0024 / M-0025 additions of au | 2 | 2 | 1 | 5 |
| 📚 Backlog | M-0032 — Repaints & Liveries | 0 | 1 | 1 | 2 |
| 📚 Backlog | M-0038 — Scrambled-Mesh Completion | 0 | 0 | 1 | 1 |
| 📚 Backlog | M-0028 — Performance Benchmark Suite (Criterion) | 0 | 0 | 1 | 1 |
| 📚 Backlog | M-0040 — Code-Quality Debt | 0 | 0 | 5 | 5 |
| 📚 Backlog | M-0041 — Documentation Repair | 0 | 0 | 1 | 1 |
| 📚 Backlog | M-0042 — CI & Toolchain Hardening | 0 | 0 | 2 | 2 |
| 📚 Backlog | M-0054 — Scenery Object Load Verification (`opts-benchmark`) | 4 | 3 | 7 | 14 |
| 📚 Backlog | Phase 4 — Simulation & Transit Follow-ups | 0 | 0 | 2 | 2 |
| 📚 Backlog | M-0004 — Transit Data Specifications | 0 | 0 | 1 | 1 |
| 📚 Backlog | Documentation Infrastructure | 0 | 0 | 1 | 1 |
| 📚 Backlog | M-0108–M-0119 — Phase 11: Advanced Systems, Realism & Continuous Impro | 0 | 0 | 11 | 11 |
| 📚 Backlog | M-0120–M-0124 — Phase 12: Visual Fidelity & Advanced Physics (proposed | 0 | 0 | 2 | 2 |
| 📚 Backlog | M-0147–M-0150 — Phase 15: AI-Optimized Code Structure & Pre-Commit Enf | 0 | 0 | 4 | 4 |
| 📚 Backlog | Phase 20 — performance (proposed 2026-12-11) | 14 | 10 | 6 | 30 |
| 📚 Backlog | Research backlog (feature research, 2026-11-22; [report](../audit/feat | 21 | 8 | 3 | 32 |
| 🧹 Deferred Cleanup | — | 4 | 0 | 22 | 26 |
| 🗄️ Recently Done | — | 9 | 13 | 152 | 174 |



Totals: 478 cards. The Backlog block (the `### 📚 Backlog` heading and all its subsections) holds 232 cards: `[ ]` 68, `[~]` 88, `[x]` 76; 25 of them sit directly under the heading. Priority emoji are present on 474 cards (none on lines 309, 558, 559, 628). `Blocked` has no cards by design (line 178: "nothing is blocked" as of 2026-12-14). `Definition of Ready`, `Definition of Done` and the three `Rule` headings hold no cards.

## 3. Open cards by theme

Open = `[ ]` or `[~]`, 224 in total. Lines are BOARD.md lines. Themes are my grouping from the card titles (**inferred**; the board has no themes). Cards in Recently Done or Deferred Cleanup are tagged. Priority emoji as written on the card.

### Performance and streaming — 36 open (in progress 11, not started 25); priority {'🟡': 25, '🟠': 6, '🟢': 4, '🔴': 1}

| Line | State | Prio | IDs / milestone | Card (short) |
|---|---|---|---|---|
| 119 | [~] | 🟡 | M-0114 | Hybrid tile and object streaming: policy (`ded7f775`) and `opts-stream-budget` (`29/29`, |
| 196 | [ ] | 🟡 | OPTS-318 | Epic: replay-driven frame benchmark from the scripted drive (no milestone, research) |
| 197 | [ ] | 🟡 | OPTS-314, OPTS-318 | Epic: route-aware tile streaming priority (time to arrival) |
| 198 | [ ] | 🟡 | OPTS-315, OPTS-318 | Epic: offline portal and cell visibility for map tiles |
| 199 | [ ] | 🟡 | OPTS-316, OPTS-318 | Epic: far-field traffic tiers with exact lane-queue handoff |
| 200 | [ ] | 🟡 | OPTS-317, OPTS-318 | Epic: DDS mip loading sized by projected texture size |
| 327 | [ ] | 🟡 | OPTS-186, M-0058 | Cold-cache first-run measurement on the three reference maps |
| 441 | [~] | 🟠 | OPTS-188, OPTS-191, M-0184 | Determinism rules for order and float paths (M-0184) |
| 444 | [~] | 🟠 | OPTS-157, M-0186 | Tile spawn budget (M-0186) |
| 445 | [~] | 🟠 | OPTS-158, M-0187 | Mirror-camera cost (M-0187) |
| 446 | [~] | 🟠 | OPTS-160, M-0188 | Tile coordinator and load path (M-0188) |
| 447 | [~] | 🟡 | OPTS-159, OPTS-183, M-0189 | Static merging and instancing (M-0189) |
| 448 | [ ] | 🟡 | OPTS-161, M-0190 | Ground composition off the frame thread (M-0190) |
| 449 | [~] | 🟡 | OPTS-162, M-0191 | Allocation and scratch buffers (M-0191) |
| 450 | [ ] | 🟢 | OPTS-163, M-0192 | Zero-copy read path for OMSI tiles and meshes (M-0192) |
| 451 | [~] | 🟡 | OPTS-164, M-0193 | Content-addressed derived-data store (M-0193) |
| 452 | [ ] | 🟢 | OPTS-167, OPTS-237, M-0194 | Script-tape compilation (research) (M-0194) |
| 453 | [ ] | 🟡 | OPTS-172, OPTS-238, M-0195 | Arc-length lookup tables for lanes (research) (M-0195) |
| 454 | [~] | 🟡 | OPTS-169, OPTS-240, M-0188 | Index sidecar for zero-parse record views of OMSI text files (research) (M-0188) |
| 455 | [~] | 🟡 | OPTS-170, OPTS-242, M-0189 | Spawn batches for tile objects (research) (M-0189) |
| 456 | [~] | 🟡 | OPTS-173, OPTS-239, M-0196 | Static CSR collision grid and per-class traffic grids (research) (M-0196) |
| 459 | [ ] | 🟡 | OPTS-238, M-0195 | Lane sample cache and obstacle-pass bench (M-0195) |
| 460 | [ ] | 🟡 | OPTS-239, M-0196 | CSR collision grid bench (M-0196) |
| 461 | [ ] | 🔴 | OPTS-162, OPTS-240 | Owner decision: counting allocator for benches and tests (unsafe policy) |
| 462 | [ ] | 🟡 | OPTS-240, OPTS-241 | Tile scanner allocation count (no milestone) |
| 463 | [ ] | 🟡 | OPTS-242, M-0189 | Spawn apply-cost measurement (M-0189) |
| 465 | [ ] | 🟡 | OPTS-174, M-0196 | New crate C1: opts-spatial-lanes (ADR-gated) (M-0196) |
| 466 | [ ] | 🟢 | OPTS-175, M-0197 | New crate C2: opts-omsi-view (ADR-gated) (M-0197) |
| 467 | [ ] | 🟡 | OPTS-176, M-0198 | New crate C3: opts-derived (ADR-gated) (M-0198) |
| 468 | [ ] | 🟠 | OPTS-177, M-0199 | New crate C4: opts-frame-ledger (ADR-gated) (M-0199) |
| 469 | [ ] | 🟡 | OPTS-178, M-0200 | New crate C5: opts-simd-math (ADR-gated) (M-0200) |
| 501 | [ ] | 🟠 | OPTS-326 | Epic: benchmark provenance and replay-driven measurement |
| 502 | [ ] | 🟡 | OPTS-326, OPTS-327 | Epic: chain-cache key from a generator fingerprint instead of a constant |
| 504 | [ ] | 🟡 | OPTS-326, OPTS-329 | Epic: stream budget spends predicted milliseconds with an AIMD correction |
| 505 | [ ] | 🟢 | OPTS-326, OPTS-330 | Epic: count Anima rule steps per tick in the frame ledger |
| 506 | [ ] | 🟡 | OPTS-331 | Owner decisions from the cross-runtime proposals |

### Rendering and weather visuals — 18 open (in progress 13, not started 5); priority {'🟡': 10, '🔴': 1, '🟠': 7}

| Line | State | Prio | IDs / milestone | Card (short) |
|---|---|---|---|---|
| 116 | [~] | 🟡 | M-0120 | Material overlays and light maps: overlay core, Off / Simple / Full setting, and audit t |
| 120 | [~] | 🟡 | M-0117 | Weather effects on driving and exhaust: grip, AI, HUD hint, exhaust puffs (`graphics.exh |
| 122 | [~] | 🟡 | OPTS-016, M-0121 | Wetness and snow on vehicles and scenery: texture flags, wetness ramp, material wetness, |
| 123 | [~] | 🟡 | OPTS-127, M-0122 | Graphics overhaul: bloom (Off/Low/Natural/High, manual-only), `opts-ambient-occlusion` ( |
| 141 | [ ] | 🔴 | M-0058 | DXT mip chains with the derived cache |
| 220 | [~] | 🟠 | OPTS-132, OPTS-133, M-0122 | Glass shades with its own normal (M-0175, OPTS-136) |
| 221 | [~] | 🟡 | OPTS-137, OPTS-138, M-0176 | Glass shades with its own normal on all vehicles and scenery (M-0176) |
| 223 | [~] | 🟠 | OPTS-148 | Snow cover on roads, footpaths and trees appears and disappears with the camera distance |
| 224 | [~] | 🟡 | OPTS-149 | Weather in the cab: rain shows inside the bus, the snow setting needs a clear rule, fall |
| 225 | [~] | 🟡 | OPTS-150, M-0117 | Exhaust puffs look like grey spheres, not smoke |
| 276 | [~] | 🟠 | M-0029 | Dynamic LOD, Frustum Culling & Occlusion Systems |
| 277 | [ ] | 🟡 | M-0048 | DLSS Upscaling (optional) |
| 324 | [ ] | 🟠 | OPTS-292, M-0057 | Reference-view sweep (6–8 views on three maps) for the scripted A/B run |
| 325 | [~] | 🟠 | OPTS-293, M-0059 | Coverage-preserving alpha mips and alpha-to-coverage |
| 326 | [ ] | 🟠 | OPTS-294, M-0060 | Physical light calibration with cited reference values; reference-surface test; a strong |
| 328 | [~] | 🟠 | M-0091 | Shadow quality and realism |
| 358 | [~] | 🟡 | OPTS-297, M-0025 | Read `Weather/*.owt` fog and `clouds.cfg`; remove hard-coded fallback lighting |
| 494 | [ ] | 🟡 | — | Exhaust looks like a flat plume, not gas or smoke |

### Content and maps (OMSI formats, maps, scenery) — 46 open (in progress 35, not started 11); priority {'🟡': 28, '🔴': 5, '🟠': 12, '🟢': 1}

| Line | State | Prio | IDs / milestone | Card (short) |
|---|---|---|---|---|
| 117 | [~] | 🟡 | OPTS-012, M-0115 | Tunnel detection and spatial zones: label a tunnel test set, prototype and compare the d |
| 143 | [ ] | 🔴 | M-0090 | Invisible walls |
| 144 | [~] | 🟡 | OPTS-110 | OPTS-110: `.rdy` reader |
| 145 | [~] | 🟡 | OPTS-111 | OPTS-111: `.rra` reader |
| 146 | [~] | 🟡 | OPTS-112 | OPTS-112: `.ocu` reader |
| 147 | [~] | 🟡 | OPTS-113 | OPTS-113: `.amf` reader |
| 148 | [~] | 🟡 | OPTS-114 | OPTS-114: `.oop` reader |
| 149 | [~] | 🟡 | OPTS-115 | OPTS-115: `.olf` reader |
| 150 | [~] | 🟡 | OPTS-116 | OPTS-116: `.html` reader |
| 151 | [~] | 🟡 | OPTS-117 | OPTS-117: `.kyb` reader |
| 152 | [~] | 🟡 | OPTS-118 | OPTS-118: `.off` reader |
| 153 | [~] | 🟡 | OPTS-119 | OPTS-119: `.xsli` reader |
| 154 | [~] | 🟡 | OPTS-120 | OPTS-120: `.itx` reader |
| 155 | [~] | 🟡 | OPTS-121 | OPTS-121: `.ipr` reader |
| 156 | [~] | 🟡 | OPTS-122 | OPTS-122: `.kennz` reader |
| 157 | [~] | 🟡 | OPTS-123 | OPTS-123: `.sichtbar` reader |
| 158 | [~] | 🟡 | OPTS-124 | OPTS-124: `.dat` reader |
| 172 | [ ] | 🟠 | OPTS-276, M-0090 | Ahlheim V5, Eichenhöhe Bf: curbs below the ground; one spline/object slab over the road |
| 231 | [~] | 🟠 | OPTS-109 | OPTS-109: OMSI reader foundation — file lookup and reading base, text branch, binary bran |
| 235 | [~] | 🟡 | OPTS-099 | OPTS-099: `[mesh]` base folder rule |
| 236 | [~] | 🟡 | OPTS-100 | OPTS-100: texture fallback chain |
| 237 | [~] | 🟡 | OPTS-101 | OPTS-101: dangling bump-map and scenery texture references |
| 238 | [~] | 🟡 | OPTS-102 | OPTS-102: `.prt`, `.hole`, `.dsc` and `.mp3` reader trace |
| 240 | [~] | 🟡 | OPTS-105, OPTS-107 | OPTS-105 and OPTS-107: map tile and inventory counts |
| 242 | [~] | 🟡 | OPTS-128 | OPTS-128: AI buses on the maps |
| 243 | [~] | 🟡 | OPTS-130, M-0120 | OPTS-130: texchange masters resolve to their default entry |
| 246 | [~] | 🟠 | OPTS-012, M-0115 | Tunnel zones: the tile loader feeds parsed splines |
| 269 | [ ] | 🔴 | M-0138 | BRT C2 full fix: the mesh loads and displays completely and accurately |
| 271 | [ ] | 🟠 | OPTS-279, M-0100 | Bus-stop sign fonts are too small (any stop of Ahlheim V5) |
| 272 | [ ] | 🟠 | OPTS-280, M-0090 | Ahlheim V5 Eichenhöhe Bf: platforms below the asphalt plane (taxi/track side) |
| 304 | [~] | 🔴 | OPTS-290, M-0067 | Water: format semantics, parser, rendering |
| 313 | [~] | 🔴 | OPTS-291, M-0090 | Content fidelity pass: pedestrians, parked/driving cars, Hamburg, Wuppertal stations and |
| 337 | [~] | 🔴 | OPTS-070, M-0024 | Implement TileGridManager and coordinate tracking |
| 339 | [~] | 🟡 | M-0024 | Implement chunk eviction and resource despawning |
| 344 | [~] | 🟡 | OPTS-071, M-0025 | Implement GroundElevationQuery raycasting interface |
| 345 | [~] | 🟢 | OPTS-071, M-0025 | Stitch the terrain normals across tile borders |
| 354 | [ ] | 🟠 | M-0024 | Extract the world loader from `opts-game/in_game` into `opts-bevy`, including traffic, p |
| 356 | [~] | 🟡 | OPTS-071, M-0025 | Verify spline-attachment repeater span/count against an OMSI reference |
| 357 | [ ] | 🟡 | OPTS-071, M-0025 | Reproduce and fix floating crossing/object on Rheinhausen |
| 391 | [~] | 🟡 | OPTS-298, M-0054 | Script-effect checks S0–S5; audio recorded only |
| 394 | [~] | 🟠 | OPTS-299, M-0054 | `F-GEOM-PARTIAL` / `F-RENDER-EMPTY` (236) and the silent `unknown` ones: `[matl_alpha] 0 |
| 395 | [ ] | 🟠 | OPTS-300, M-0054 | `F-TEXT-NOT-SHOWN` (408): text textures fed by named string variables; missing font bitm |
| 396 | [ ] | 🟠 | OPTS-301, M-0054 | `F-GEOM-OUTSIDE` / `F-XFORM-SCALE` (104): harness false verdicts on thin silhouettes and |
| 397 | [~] | 🟠 | M-0054 | `F-SCO-PARSE` / `F-MESH-PARSE` (13) and 61 version-10 map tiles |
| 398 | [ ] | 🟠 | OPTS-302, M-0054 | `F-MESH-PROTECTED` (1,644): keyed meshes without twin that the decoder rejects |
| 399 | [ ] | 🟠 | OPTS-303, M-0054 | `F-MESH-MISSING` (343): `.o3d` absent from the installation (data defect); optional repa |

### Vehicles and simulation — 46 open (in progress 35, not started 11); priority {'🟡': 23, '🔴': 3, '🟠': 13, '🟢': 7}

| Line | State | Prio | IDs / milestone | Card (short) |
|---|---|---|---|---|
| 105 | [~] | 🟡 | M-0161 | M-0161 Rail control scheme |
| 107 | [~] | 🟡 | M-0153 | M-0153 Stop request and stop-door interlocks |
| 108 | [~] | 🟡 | M-0154 | M-0154 Alighting on the real stop sequence |
| 109 | [~] | 🟡 | M-0157 | M-0157 Breakdowns, failures and repair |
| 113 | [~] | 🔴 | OPTS-075, M-0053 | Trailer-front seam: yaw, render pivot and sim elevation fixed on `master`; pivot about t |
| 114 | [~] | 🔴 | M-0100 | Vehicle controls and systems: the driver's workplace is partly done |
| 115 | [~] | 🔴 | OPTS-074, M-0100 | Dashboard displays and ticket printers work |
| 118 | [~] | 🟡 | M-0111 | AI traffic depth: lane change, resume rule, right-of-way, and signal compliance verified |
| 121 | [~] | 🟡 | M-0118 | OMSI event system research and consolidation: research/design, census script (`96f95d3c` |
| 124 | [~] | 🟡 | OPTS-014, OPTS-042, M-0123 | Fuel and battery state: model, setting, save section, RPC, HUD gauge, `tank_percent`, an |
| 125 | [~] | 🟡 | OPTS-025, OPTS-027, M-0073 | Passenger load: reopened 2026-11-18 |
| 139 | [ ] | 🟡 | M-0022 | Articulated trailers follow kinematically; joint angle to scripts; bellows skinned |
| 140 | [ ] | 🟡 | M-0032 | Repaints applied in game, `--livery` |
| 169 | [~] | 🟠 | OPTS-036, M-0152 | Free-drive boarding rule and a `bus = None` boarding test |
| 171 | [ ] | 🟠 | OPTS-039, OPTS-040 | Choppy first-person driving: frame-time measurement, drive-state logging, heave and pitc |
| 173 | [ ] | 🟠 | OPTS-052, M-0135 | Vehicle overrides and visual editor (Phase 14) |
| 174 | [~] | 🟡 | OPTS-277, M-0027 | Audio spec: script variables in `[volcurve]` and OMSI's `[3d]` fall-off |
| 213 | [~] | 🟢 | OPTS-195 | OPTS-195: Spurhalteassistent (lane-keeping hint, decision 0087) |
| 218 | [~] | 🟠 | OPTS-153 | Rail vehicles drive on the normal railroads, not on their own track (Wuppertal2 Schwebeb |
| 226 | [~] | 🟠 | OPTS-151 | The SD200 creeps from rest in neutral and in drive with the pedal released; the flat gro |
| 253 | [~] | 🟠 | M-0152 | M-0152 Free-drive boarding rule |
| 257 | [~] | 🟡 | M-0162 | M-0162 Overhead line and pantograph input |
| 258 | [~] | 🟡 | M-0163 | M-0163 Cabin climate: auxiliary heater and HVAC |
| 262 | [~] | 🟠 | OPTS-072, M-0049 | AI road traffic: debug overlay, `traffic.*` control methods |
| 263 | [~] | 🟠 | M-0050 | Pedestrians: crossings and signals, holidays, separation/LOD |
| 264 | [~] | 🟡 | M-0045 | Script-driven animation: SD200 screenshot check, `delay` |
| 267 | [~] | 🟠 | M-0139 | Sounds of scenery objects and splines |
| 268 | [~] | 🟠 | M-0140 | Sounds of AI traffic |
| 270 | [~] | 🟠 | OPTS-313, M-0049 | Blocking paths for specific vehicle types |
| 286 | [~] | 🟠 | OPTS-027, M-0101 | Doors, Passengers, Tickets and Cash |
| 287 | [~] | 🟡 | M-0102 | Sound Events and Force Feedback |
| 288 | [~] | 🟡 | M-0103 | AI Scripts Near the Player |
| 289 | [~] | 🟡 | M-0105 | Course Geometry and Path Recognition |
| 331 | [ ] | 🟡 | OPTS-295, M-0053 | Q-ART-01 sign check (screenshot in a right-hand curve) |
| 334 | [~] | 🟢 | OPTS-075, M-0053 | `[couple_front]`, chains > 4, trailers for AI and parked vehicles |
| 351 | [~] | 🟡 | OPTS-296, M-0027 | Implement one-shot trigger system and cockpit acoustics |
| 362 | [~] | 🟢 | M-0032 | Runtime repaint switching; repaints for AI and parked vehicles |
| 475 | [~] | 🟢 | OPTS-042, M-0123 | RG-01 Electric bus state of charge |
| 476 | [ ] | 🟢 | OPTS-043, M-0165 | RG-02 ABS and ASR driver aids |
| 480 | [ ] | 🟠 | OPTS-047, M-0156 | RG-06 Career and progression |
| 486 | [~] | 🟢 | OPTS-053, M-0156 | RG-12 Stop-dependent fares and fare computation |
| 487 | [ ] | 🟢 | OPTS-054, M-0049 | OPTS-054 Roaming emergency and service vehicles (owner request, not a research item) |
| 491 | [ ] | 🟡 | OPTS-304 | MAN NLC 21: engine sound is silent inside the trailer |
| 495 | [ ] | 🟡 | OPTS-305 | AI vehicle sounds are all the same and too loud, especially inside the bus |
| 512 | [ ] | 🟡 | OPTS-311, M-0108 | Vehicle assets are not released on despawn _(in Deferred Cleanup)_ |
| 655 | [~] | 🟡 | M-0158 | M-0158 Depot wash and tanking _(in Recently Done)_ |

### UI, input and accessibility — 24 open (in progress 13, not started 11); priority {'🟠': 7, '🟡': 10, '🟢': 7}

| Line | State | Prio | IDs / milestone | Card (short) |
|---|---|---|---|---|
| 142 | [ ] | 🟠 | M-0084 | Camera: driver view from the `.bus` preset; driver hidden in cockpit/ego; Alt menu *Jump |
| 222 | [~] | 🟠 | OPTS-146 | Settings pane does not scroll (Graphics page: the lower rows are unreachable) |
| 259 | [~] | 🟠 | OPTS-015, M-0164 | M-0164 Help controls table complete and reverse-checked |
| 265 | [~] | 🟠 | M-0143 | Driving with the mouse |
| 266 | [~] | 🟠 | OPTS-049, M-0035 | Rebind every key, hints that follow the binding, reset to defaults |
| 295 | [~] | 🟡 | M-0062 | M-0062: App Shell and Flow — deliverables implemented (`f7c7b91d`, `e0b889ec`, `9a58a53a |
| 296 | [~] | 🟡 | OPTS-285, M-0027 | Settings registry: the last "not available yet" rows |
| 297 | [ ] | 🟡 | OPTS-049, M-0035 | Gamepad and wheel rebinding |
| 298 | [ ] | 🟢 | OPTS-286, M-0061 | Open from M-0061 part A: |
| 299 | [ ] | 🟡 | OPTS-287, M-0064 | HUD review sign-off, glance-time measurement |
| 300 | [ ] | 🟠 | OPTS-288, M-0065 | Run the moderated usability test (5 participants, 6 tasks) |
| 301 | [ ] | 🟡 | OPTS-289, M-0071 | Open from the accessibility audit: |
| 482 | [~] | 🟢 | OPTS-049, M-0035 | RG-08 Gamepad, wheel and driver's desk input |
| 488 | [~] | 🟡 | OPTS-055, M-0174 | OPTS-055 Key chip width and row alignment in the Help and Settings screens (QoL, owner re |
| 489 | [~] | 🟡 | OPTS-056, M-0065 | OPTS-056 Reset label unreadable on the light theme (QoL with an accessibility angle, owne |
| 490 | [~] | 🟡 | OPTS-273 | Doors 3 and 4 do not open with Shift+/ or Shift+\ |
| 492 | [~] | 🟡 | OPTS-274 | Wipers cannot be switched on except with the W key |
| 493 | [~] | 🟡 | OPTS-275 | Vehicle list: long names are cut off |
| 496 | [ ] | 🟢 | OPTS-306 | Default bus camera is too close: the trailer is not fully visible |
| 497 | [ ] | 🟢 | OPTS-307 | Cockpit view cannot be zoomed: the mouse wheel only cycles views |
| 498 | [ ] | 🟢 | OPTS-308 | Camera does not follow the steering |
| 499 | [ ] | 🟢 | OPTS-309 | 3D vehicle preview in the spawn menu, with repaints and modules live |
| 500 | [ ] | 🟢 | OPTS-310 | Ego view linked to the player character is missing |
| 637 | [~] | 🟠 | OPTS-146 | Settings pane: Page Up/Down, Home, End and the wheel under the pause menu _(in Recently Done)_ |

### Tooling and gates — 6 open (in progress 5, not started 1); priority {'🟡': 3, '🔴': 1, '🟠': 2}

| Line | State | Prio | IDs / milestone | Card (short) |
|---|---|---|---|---|
| 207 | [~] | 🟡 | OPTS-278 | Modular local CI: `scripts/local-ci.sh` runs the modules in `scripts/ci/checks/` |
| 249 | [~] | 🟡 | OPTS-018, OPTS-019, M-0049 | Overlay, indicators, bloom and CLI: tests and docs |
| 315 | [~] | 🔴 | M-0074 | Roadmap drift audit, intake rule, consistency checks, gap analysis |
| 503 | [ ] | 🟡 | OPTS-328, OPTS-331 | Epic: fixtures at run time, so the post-restore touch is not needed |
| 568 | [~] | 🟠 | OPTS-232 | OPTS-232: gate runs only what the change touches, with targeted tests _(in Recently Done)_ |
| 571 | [~] | 🟠 | OPTS-235 | OPTS-235: commit tier without tests, run before each commit (option D, accepted 2026-12-2 _(in Recently Done)_ |

### Scripting language and editor — 26 open (in progress 12, not started 14); priority {'🟡': 17, '🟠': 8, '🔴': 1}

| Line | State | Prio | IDs / milestone | Card (short) |
|---|---|---|---|---|
| 201 | [~] | 🟡 | OPTS-215, OPTS-216, M-0202 | OPTS scripting language and built-in editor: research and strategy |
| 203 | [~] | 🟡 | M-0207 | Native content pack & VBL scripting strategy (Phase 23: `M-0207`) |
| 204 | [~] | 🟡 | OPTS-224, OPTS-226, M-0202 | Editor MVP: L2 editing buffer and opts-gui view (M-0202) |
| 278 | [ ] | 🟡 | OPTS-145, M-0051 | OPTS-145: editor builder tool for procedural generation (houses, rails, walkways, streets |
| 279 | [~] | 🟠 | M-0046 | Editor Mode |
| 280 | [ ] | 🟠 | M-0055 | `opts-script_editor` — specification model and script generator |
| 281 | [ ] | 🟠 | OPTS-226, M-0056 | `opts-visual_script_editor` — visual editor for vehicle script sets |
| 282 | [ ] | 🟠 | M-0092 | `opts-script_engine` — the script runtime as a crate |
| 283 | [~] | 🔴 | M-0097 | Script Physics Contract: Torque, Brakes and Wheels |
| 284 | [~] | 🟠 | M-0100 | Script Textures: Canvas, Fonts and the `ST*` API |
| 285 | [ ] | 🟠 | OPTS-282, OPTS-283 | Open from the same report: |
| 586 | [ ] | 🟠 | OPTS-223 | OPTS-223: host surface note _(in Recently Done)_ |
| 592 | [~] | 🟡 | OPTS-252, M-0208 | OPTS-252: Epic: Anima, the OPTS content language (M-0208) _(in Recently Done)_ |
| 593 | [ ] | 🟡 | OPTS-253, M-0208 | OPTS-253: Research: one definition of the content language for both compilers (M-0208) _(in Recently Done)_ |
| 594 | [~] | 🟡 | OPTS-255, M-0208 | OPTS-255: Anima specification, part 1: types and objects (M-0208) _(in Recently Done)_ |
| 595 | [~] | 🟡 | OPTS-256, M-0208 | OPTS-256: Anima specification, part 2: instances (M-0208) _(in Recently Done)_ |
| 596 | [~] | 🟡 | OPTS-257, M-0208 | OPTS-257: Anima specification, part 3: world (M-0208) _(in Recently Done)_ |
| 597 | [~] | 🟡 | OPTS-258, M-0208 | OPTS-258: Anima specification, part 4: time and rules (M-0208) _(in Recently Done)_ |
| 598 | [~] | 🟡 | OPTS-260, M-0209 | OPTS-260: Anima lexer (M-0209) _(in Recently Done)_ |
| 599 | [ ] | 🟡 | OPTS-260, OPTS-261, M-0209 | OPTS-261: Anima parser: declarations and types (M-0209) _(in Recently Done)_ |
| 600 | [ ] | 🟡 | OPTS-261, OPTS-262, M-0209 | OPTS-262: Anima parser: statements and expressions (M-0209) _(in Recently Done)_ |
| 601 | [ ] | 🟡 | OPTS-262, OPTS-263, M-0209 | OPTS-263: Anima type checker without ownership (M-0209) _(in Recently Done)_ |
| 602 | [ ] | 🟡 | OPTS-320 | Epic: Anima compile speed (parse, check, startup) _(in Recently Done)_ |
| 603 | [ ] | 🟡 | OPTS-321 | Epic: Anima run speed and memory per instance _(in Recently Done)_ |
| 604 | [ ] | 🟠 | OPTS-322 | Epic: Anima budget and cost measurement _(in Recently Done)_ |
| 605 | [ ] | 🟡 | OPTS-323 | OPTS-323: Anima performance: owner decisions D1 to D5 _(in Recently Done)_ |

### Toolkit and crate architecture — 11 open (in progress 7, not started 4); priority {'🟡': 4, '🟢': 2, '🔴': 1, '🟠': 4}

| Line | State | Prio | IDs / milestone | Card (short) |
|---|---|---|---|---|
| 205 | [~] | 🟡 | OPTS-200, OPTS-201, M-0201 | Blender agent toolkit for OPTS content: research and strategy |
| 206 | [ ] | 🟢 | OPTS-264, OPTS-265, M-0210 | Vehicles and complex objects from pictures: research and strategy |
| 227 | [~] | 🟡 | M-0177 | Migrate opts-bevy off the opts-core OMSI facade (M-0177) |
| 232 | [~] | 🔴 | OPTS-084, OPTS-095 | OPTS-126: decouple the five crates from Bevy through the `opts-bevy` facade |
| 233 | [~] | 🟠 | OPTS-127 | OPTS-127: direct Bevy dependencies outside the exempt crates (rule 4), facade rule |
| 247 | [ ] | 🟠 | OPTS-031, OPTS-032 | Scale and boundary: a dated burn-down per engine crate, one adapter per format; extend t |
| 273 | [ ] | 🟠 | OPTS-281 | Migrate the engine crates to `opts-model`, module by module |
| 307 | [~] | 🟠 | M-0081 | `opts-hardware` crate: privacy charter, profile, probes, recommendations |
| 532 | [ ] | 🟢 | — | 🟢 Consolidate entity spawning boilerplate between `spawn` and `spawn_child` in ` _(in Deferred Cleanup)_ |
| 577 | [~] | 🟡 | OPTS-208 | OPTS-208: Blender bench kit, step 1 (spec check) _(in Recently Done)_ |
| 578 | [~] | 🟡 | OPTS-208, OPTS-210 | OPTS-210: committed fixtures `assets/test/bench/` (blocked) _(in Recently Done)_ |

### Docs and planning — 7 open (in progress 4, not started 3); priority {'🟡': 5, '🟠': 2}

| Line | State | Prio | IDs / milestone | Card (short) |
|---|---|---|---|---|
| 209 | [ ] | 🟡 | — | Desk research of 2026-12-23: act on 14 notes covering 38 issues |
| 234 | [~] | 🟡 | OPTS-098 | OPTS-098: evidence legend and mutation-test statements |
| 239 | [~] | 🟡 | OPTS-103 | OPTS-103: spec metadata vs `opts-core` drift |
| 241 | [~] | 🟡 | OPTS-108 | OPTS-108: knowledge hub validation check |
| 530 | [ ] | 🟠 | — | 🟠 Pending OMSI verification: [list](../src/architecture/pending-omsi-verificatio _(in Deferred Cleanup)_ |
| 534 | [ ] | 🟡 | — | 🟡 Reconcile stale Open Questions in promoted specifications (`o3d.md`, `x.md`, ` _(in Deferred Cleanup)_ |
| 591 | [~] | 🟠 | OPTS-251, M-0182 | OPTS-251: Board cards without an issue file, and when BOARD.md becomes generated _(in Recently Done)_ |

### Other (research ideas, product scope) — 4 open (in progress 0, not started 4); priority {'🟢': 4}

| Line | State | Prio | IDs / milestone | Card (short) |
|---|---|---|---|---|
| 479 | [ ] | 🟢 | OPTS-046 | RG-05 Multiplayer and co-op dispatch |
| 481 | [ ] | 🟢 | OPTS-048, M-0172 | RG-07 Scenarios, challenges and scoring |
| 483 | [ ] | 🟢 | OPTS-050 | RG-09 Virtual reality |
| 484 | [ ] | 🟢 | OPTS-051, M-0031 | RG-10 Community content sharing and distribution |


## 4. Cards waiting on the owner or on data

**Owner decision or owner/lead sign-off (22 cards, plus 2 waiting for the project lead's review):**
- Lines 199, 209, 218, 225, 227, 233, 236, 243: named owner decisions, e.g. far-field traffic fidelity (199, OPTS-316), the exhaust look A/B/C (225, OPTS-150), the texture fallback chain (236, OPTS-100), the rail AI question (218, OPTS-153), the rule-4 Bevy list (233, OPTS-127), and the remaining facade slices of M-0177 (227).
- Lines 295, 297, 299: sign-offs (M-0062 golden and two-click sign-off; gamepad/wheel rebinding needs a desk-interface decision; HUD review).
- Line 399: optional repair of `F-MESH-MISSING` (decision card).
- Line 461 (🔴): owner decision on a counting allocator for benches and tests (unsafe policy).
- Lines 476, 479, 480, 481, 483, 486, 487: research items whose owner decisions of 2026-11-22 are recorded, but which have no milestone or are still proposals.
- Line 503: a CLAUDE.md rule change needs the owner (OPTS-331). Line 506: owner decisions from the cross-runtime proposals.
- Lines 313 and 315 (🔴): waiting for the project lead (content registry MI-0059 to MI-0062; roadmap drift gap analysis of 2026-10-29).

**Waiting for an in-game run, a screenshot, a measurement or an owner machine (32 cards):**
- In-game checks: 105 (M-0161 lever feel), 107 (M-0153 lamp and door interlocks), 108 (M-0154 dated check on a timetabled line), 109 (M-0157 acceptance 3), 113 (trailer body by eye), 139 (articulated bus look), 140 (repaints review), 141 (DXT mip shimmer, project lead), 143 (invisible walls, project lead), 169 (free-drive boarding at a timetabled stop), 224 (rain and snow captures), 226 (SD200 before/after), 235 (`[mesh]` rule, Q-R01), 237 (bump-map look), 242 (AI buses, visual check), 264 (SD200 screenshot; needs display and OMSI install), 271 (sign fonts; needs screenshot or OMSI reference), 331 (Q-ART-01 screenshot in a right-hand curve), 345 (steep-border screenshot), 356 (OMSI reference for spline repeater).
- Measurements: 118 (M-0111 before/after), 120 (M-0117 frame time), 171 (choppy driving frame time), 223 (snow cover; no game capture), 327 (cold-cache first run, Köln), 444 (tile spawn), 445 (five-run Spandau mirror cost), 447 (static merging; bench blocked, no installed game data on the agent host), 450 (zero-copy; needs installed maps), 463 (spawn apply cost; needs owner machine), 499 (3D preview render cost first).
- Other: 300 (moderated usability test, 5 participants).


## 5. Inconsistencies and cited paths

**Commit hashes that do not resolve** (`git cat-file -e <hash>^{commit}` in this clone, `df9593de`):
- Line 232 (OPTS-126 epic, `[~]`): `a34fabd1`, `b1135e1a`.
- Line 269 (BRT C2 full fix, 🔴, `[ ]`): `f8e77c40`.
- Line 328 (shadow quality and realism, M-0091, `[~]`): `3d37663e`.
- Line 533 (`[x]`, link normalization sweep): `5037f89a`, the audit commit the card names.
- Line 567 (`[x]`, OPTS-231): `6d5520b9`. Line 629 (`[x]`, OPTS-129): `09300cc8`.
- **(inferred)** The commits may exist on branches this clone has not fetched. Not checked against remote branches.

**Checker blind spots**
- `scripts/planning/board_status.py` matches only `` ^- \[([ x~])\] `` (CARD, line 36). `scripts/roadmap_audit.py` H01 matches only `- [x] `. Neither reads the 77 backtick-form cards: Review 139–158, Deferred Cleanup 516–539, Recently Done 703–749 and 814.
- Hash coverage: 40 of 57 backtick `[x]` cards have no hash that git resolves. H01 reports 17 findings, all explained in `docs/dev/roadmap-audit-known.txt`. My own scan finds 19 bracket-form `[x]` cards with no resolving hash. The difference of two is not explained; not investigated.
- `board_status.py` compares only a card's own issue (the ISS number in its bold title). Of 119 issues with no own card, it compares none.

**Cards that disagree with their issue file**
- Official (`board_status.py report`, exit 0, all 5 in `docs/planning/board-status-known.txt`): OPTS-048 (line 481, `[ ]`, file in-progress), OPTS-159 (447, `[~]`, file backlog), OPTS-188 (441, `[~]`, file done), OPTS-196 (106, `[x]`, file in-progress), OPTS-197 (557, `[x]`, file in-progress).
- Not compared by the checker; my reading (**inferred**): OPTS-167 (457, `[x]` "Follow-up of OPTS-167", file backlog); OPTS-226 (281, `[ ]`, file in-progress); OPTS-049 (297, `[ ]`, in-progress); OPTS-071 (357, `[ ]`, in-progress); OPTS-052 (173, `[ ]` in Ready, file done); OPTS-018 (249, `[~]`, file done); OPTS-014 (124, `[~]`, file done). OPTS-016 (122, `[~]`, file done) is a title match only: its own card is the `[x]` line "Snow on scenery", so this is probably not a conflict.

**Cards in the wrong section**
- Open in Recently Done: 568, 571, 577, 578, 591, 592, 594–598, 637, 655 (`[~]`, 13 cards); 586, 593, 599–605 (`[ ]`, 9 cards).
- `[x]` in open sections: 103 (OPTS-192) and 106 (M-0159) in In Progress; 168 and 170 in Ready; 202, 211 and 215 in Backlog.
- Ready has 3 `[ ]` (171, 172, 173) and 2 `[~]` (169, 174). The health table asks for at least 3 not started; the count is at the limit.
- Review (lines 139–158): 5 `[ ]` and 15 `[~]`; the 15 OPTS-110 to OPTS-124 readers are `in-progress` in their files. Consistent.

**Cited paths, IDs and milestones that do not exist**
- Issue IDs with no file under `docs/planning/issues/` (19): OPTS-007, 008, 009, 010, 015, 017, 019, 020, 021, 022, 023, 024, 029, 031, 032, 038, 039, 040, 041. I checked three (OPTS-007, 031, 039): all three appear in `docs/audit/issues-2026-11-18.md`; the rest are not checked. Open cards that name them: 171 (OPTS-039 to OPTS-041, Ready, `[ ]`), 247 (OPTS-031 and OPTS-032, `[ ]`), 249 (OPTS-019, OPTS-020), 259 (OPTS-015).
- Milestone M-0031 is cited on line 484 (RG-10, community content); there is no `M-0031.md` under `docs/src/roadmap/`.
- Paths gone from the repository: line 545 `docs/crates/adr/` (ADR-0003 card, `[x]`); line 698 `docs/dev/crate-budget.txt` (OPTS-034, "dropped", `[x]`); line 523 `crates/opts-omsi/src/formats/x/parse.rs:388` (`[x]`, "done in M-0040"; the file is not at that path).
- Glob or symbol paths, not files: lines 108, 209, 215, 249, 517, 531.
- Roadmap audit findings (all explained in `docs/dev/roadmap-audit-known.txt`): R02 for M-0022, M-0023 and M-0028 (ROADMAP entry state differs from a complete milestone); B02 for M-0084 (complete, but open card on line 142); F01 for field-report row R-19 (no milestone).

**Legend and health table**
- The legend (lines 32–48) defines 🔴, 🟡 and 🟢 but not 🟠. 🟠 is used on 151 cards.
- Health table (line ~855, dated 2026-12-24): WIP 18, against 17 `[~]` in In Progress now. Ready "4 not started", against 3 `[ ]` now. Deferred Cleanup "4 open" matches.

**Sections with no cards**: Blocked (line 178, empty by design; its note says nothing is blocked as of 2026-12-14). The Definition sections and the three Rule headings hold no cards.

## 6. Files

- This report: `docs/dev/research/project-report-2027-01/02-board-state.md`.
- Scratch (not committed): `/home/user/opts-scratch-logs/report/board.json`, `/home/user/opts-scratch-logs/report/parse_board.py`, `/home/user/opts-scratch-logs/report/themes.py`, `/home/user/opts-scratch-logs/report/roadmap_audit.txt`.
