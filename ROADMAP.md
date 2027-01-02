# 🚌 OPTS (Open Public Transport Simulator) Roadmap

> 📌 This file is canonical. [`docs/src/roadmap/README.md`](docs/src/roadmap/README.md) is the book's generated copy (same content, links rewritten). Per-phase folders with milestones: [`docs/src/roadmap/`](docs/src/roadmap/).

**Vision:** A free, open-source public transport simulator built in Rust and Bevy, capable of natively loading and simulating OMSI 2 assets.

**Core Philosophy:** 📖 *Documentation-Driven Development.* We write the specifications, format definitions, and architecture docs before writing the implementation code. The documentation is the source of truth.

---

## 🧭 The Phases

| Phase | Goal | Status | Folder |
| :--- | :--- | :--- | :--- |
| 🏗️ **Phase 0** — Foundation & Documentation Infrastructure | skeleton, workspace, governance, docs pipeline | 🟢 complete — repository on GitHub, Pages live (https://louisgoodnews.github.io/opts/, `deploy-docs` green since 2026-10-13) | [`phase-0/`](docs/src/roadmap/phase-0/README.md) |
| 📝 **Phase 1** — OMSI Format Specification | document every OMSI 2 format before writing parsers | 🟡 nearly complete — 11 of 12 milestones done (M-0004: all deliverables written incl. GTFS notes `a01ee2a7`; maintainer review open); 20 format pages 🟢 Specified, 23 🟡 Draft; ADR-0002 provenance check open | [`phase-1/`](docs/src/roadmap/phase-1/README.md) |
| ⚙️ **Phase 2** — `opts-core` Implementation | parsers and data model | 🟢 complete (code lives in `opts-omsi` since Phase 13; `opts-core` is a re-export facade) | [`phase-2/`](docs/src/roadmap/phase-2/README.md) |
| 🎨 **Phase 3** — `opts-bevy` Integration | loaders, coordinates, rendering, GUI foundation | 🟢 complete | [`phase-3/`](docs/src/roadmap/phase-3/README.md) |
| 🚌 **Phase 4** — `opts-sim` & `opts-game` | simulation and the game binary | 🟡 in progress — 16 of 33 milestones done: [done](docs/src/roadmap/phase-4/README.md#done) and [open](docs/src/roadmap/phase-4/README.md#open) lists | [`phase-4/`](docs/src/roadmap/phase-4/README.md) |
| ⚡ **Phase 5** — Tooling, Performance & Optimization | benchmarks, LOD, culling, profiling, CLI inspection | 🟡 in progress — control protocol, hot reload, Bevy 0.19 and 0.20 upgrades, scene trace, settings protocol, instancing and reflections research done; scenery benchmark Phases A, B, D done; CI runs on GitHub and is fully green since 2026-10-25 (Linux, Windows, macOS, docs; `8893c9f5`, M-0042), Pages live; benchmarks (M-0028) done 2026-11-05; tile LOD (M-0029) and DLSS open | [`phase-5/`](docs/src/roadmap/phase-5/README.md) |
| 🌐 **Phase 6** — Modding Ecosystem & Community Content | modding guide, packaging tools, repaint system | 🟡 in progress — M-0032 (repaints: selection, AI/parked/depot repaints shipped) and M-0051 (editor mode, Sprint 1 started 2026-12-09) in progress; M-0055, M-0056 and M-0092 specified, not started | [`phase-6/`](docs/src/roadmap/phase-6/README.md) |
| 🚀 **Phase 7** — Release & Cross-Platform Distribution | CI matrix, packaging, v0.1.0-alpha release | 🟡 started — first slices of key rebinding (M-0142) and mouse driving (M-0143) 2026-10-20; release engineering, user manual, gamepad/wheel rebinding open | [`phase-7/`](docs/src/roadmap/phase-7/README.md) |
| 🖼️ **Phase 8** — Visual Quality & Realism | texture filtering, mipmaps, foliage coverage, reality-calibrated colour, Vivid default look | 🟡 first stage reviewed 2026-10-25 (sampler and mip chains accepted, looks too weak); DXT chains with a derived cache done 2026-10-25 | [`phase-8/`](docs/src/roadmap/phase-8/README.md) |
| 🧭 **Phase 9** — User Interface & Experience | evidence-based UI: looks, feel, flow, expandability; app shell, settings system, HUD, accessibility | 🟡 design approved 2026-10-12; shell, wizard, settings, HUD, automatic accessibility part and M-0070/71/75/76/83/86/88/130/145 done; open: usability test, gamepad/wheel rebinding, HUD sign-off, language-pack trial | [`phase-9/`](docs/src/roadmap/phase-9/README.md) |
| 🧩 **Phase 10** — Sessions, World Completeness & Vehicle Dynamics | water, session vehicles and save/restore, mesh fidelity, per-vehicle mass/suspension/brakes on a world physics | 🟡 in progress — M-0068, M-0069, M-0073, M-0077, M-0078, M-0106 done; M-0066 complete (project-lead sign-off tracked in OPTS-197); M-0067, M-0090 have open items; M-0079 and M-0138 deferred, M-0104 obsolete | [`phase-10/`](docs/src/roadmap/phase-10/README.md) |
| 🔭 **Phase 11** — Advanced Systems, Realism & Continuous Improvement | in-game map, QoL and accessibility settings, AI traffic depth, scheduled transport, weather effects, event-system research | 🟡 approved 2026-10-20, in progress — M-0108, M-0109, M-0110, M-0112, M-0113, M-0116, M-0119 done; M-0111, M-0114, M-0115, M-0117, M-0118 in progress | [`phase-11/`](docs/src/roadmap/phase-11/README.md) |
| 🎨 **Phase 12** — Visual Fidelity & Advanced Physics | dirt and light maps, wetness and snow, graphics overhaul, fuel and battery, passenger load | 🟡 approved 2026-10-20 — M-0124 reopened 2026-11-18 (dynamic-mass item open); M-0120–M-0123 and M-0175 in progress; M-0176 proposed | [`phase-12/`](docs/src/roadmap/phase-12/README.md) |
| 🏗️ **Phase 13** — Crate Architecture: Legacy vs. Native Separation | `opts-omsi` (legacy parsers, leaf adapter), `opts-model` (native TOML), shared base crate; no engine crate depends on `opts-omsi` | 🟡 partly delivered, consumer migration open — detail in [#6](https://github.com/louisgoodnews/opts/issues/6) | [`phase-13/`](docs/src/roadmap/phase-13/README.md) |
| 🛠️ **Phase 14** — Vehicle Overrides & Visual Editor | `VehicleProfile` TOML patch layer (sound, script, constant, mesh swaps with validation) and an in-game visual mesh editor | 📝 proposed 2026-10-19, design first | [`phase-14/`](docs/src/roadmap/phase-14/README.md) |
| 🤖 **Phase 15** — AI-Optimized Code Structure & Pre-Commit Enforcement | 150-line source file rule (owner decision 2026-11-15), 80-line function ratchet, `SystemParam` bundling, and `< 1.5 s` pre-commit enforcement | 🟢 complete — M-0147, M-0148, and M-0149 done 2026-10-28 (against the 250/350-line limits then in force; 120 files split, structure-known.txt emptied then); M-0150 done 2026-10-30 (0 functions over 80 lines, 0 signature allows); M-0151 🟢 Complete (2026-11-16): all files under the 150-line limit; acceptance 3 (`//!` module doc, enforced by `structure_audit.py`) and G1 (`./scripts/local-ci.sh` passes on the final tree) met| [`phase-15/`](docs/src/roadmap/phase-15/README.md) |
| 🚌 **Phase 16** — Feature parity with OMSI: bus operation | close the OMSI bus-operation gaps in the order of player impact: free-drive boarding, failures and repair, cash desk and change, timetable circuits, stop requests, stop sequence, voices, depot service | 🟡 in progress — proposed 2026-11-18 from the [OMSI parity matrix](docs/audit/omsi-parity-matrix-2026-11-18.md) (GAP-01, 03, 06, 07, 08, 14, 16, 19); M-0155 done in code (`4cd96cd1`), M-0152, M-0153 (`7b945eb4`), M-0154, M-0156, M-0157, M-0158 and M-0159 in progress, all on `master`; in-game checks open | [`phase-16/`](docs/src/roadmap/phase-16/README.md) |
| 🏙️ **Phase 17** — Feature parity: world, traffic and vehicle systems | close the remaining OMSI parity gaps in the world, traffic, rail and vehicle systems; reuses in-progress milestones where they exist | 📝 proposed 2026-11-18 (GAP-02, 04, 05, 09, 10, 11, 12, 13, 15, 17, 18); M-0053, M-0115, M-0111, M-0050 and M-0121 already in progress | [`phase-17/`](docs/src/roadmap/phase-17/README.md) |
| 🧪 **Phase 18** — Feature research backlog (proposed 2026-11-22) | record the owner's decisions on the OMSI 2 and LOTUS feature research; one proposed milestone for each item placed in scope (ABS and ASR, TrackIR, career, driver's desk, component swaps, stop-dependent fares, collision response, scenario editor scoring, roaming emergency vehicles, Help and Settings alignment (QoL)) | 📝 proposed 2026-11-22 (M-0165 to M-0174); M-0170 (stop-dependent fares) in progress since 2026-12-02 (first slice `bf4401a4`); the other nine are not approved to start | [`phase-18/`](docs/src/roadmap/phase-18/README.md) |
| 🧱 **Phase 19** — Template Alignment (standard crates) | the three standard crates of the template as `opts-cli`, `opts-logging` and `opts-debugging`, with the template's acceptance rules (OPTS-152) | 📝 proposed 2026-12-09; D1 to D3 decided 2026-12-09 (extend `opts-cli` and `opts-logging`; `opts-debugger` kept, `opts-debugging` created); D4 open | [`phase-19/`](docs/src/roadmap/phase-19/README.md) |
| ⚡ **Phase 20** — Performance and machine utilisation | measurement trustworthiness, traffic tick, tile spawn budget, mirror cost, static merging, coordinator, ground composition, allocation, zero-copy reads, derived data; research and ADR-gated crates (audit `docs/dev/audits/perf-paradigms-2026-12-11.md`) | 🟡 in progress — proposed 2026-12-11; all ten owner questions decided 2026-12-11 (OPTS-180 to OPTS-189); M-0185 done 2026-12-13 (`5cddc00a`), M-0183, M-0184, M-0186 and M-0188 in progress, the other milestones of M-0187 to M-0200 proposed | [`phase-20/`](docs/src/roadmap/phase-20/README.md) |
| 🧰 **Phase 21** — Content authoring tooling | an AI agent creates OPTS content in Blender with an SDK and the local CI as its check; research and strategy first (M-0201, OPTS-200) | 📝 proposed 2026-12-25; research and strategy written, owner decisions D1 to D7 answered; implementation issues OPTS-207 to OPTS-214 not started | [`phase-21/`](docs/src/roadmap/phase-21/README.md) |
| 🧩 **Phase 22** — OPTS scripting language and built-in editor | an OPTS scripting language for vehicle, person and object scripts and the core application, with an IDE-like editor; research and strategy first (M-0202, OPTS-215) | 📝 proposed 2026-12-25; research and strategy written, owner accepted decisions D1 to D8; OPTS-220 (language crate) done on its branch; OPTS-221 to OPTS-227 not started | [`phase-22/`](docs/src/roadmap/phase-22/README.md) |
| 🔌 **Phase 23** — VBL Compatibility | native compatibility with the Vehicle Behaviour Language (VBL, `.vbl`) as a high-level front-end compiling to `opts-script-lang`: SI/transit units, diagnostics, portal acoustics, vehicle-local spatial zones, and native pack strategy (M-0203–M-0207); design of Anima, the OPTS content language (M-0208, in progress) | 🟡 M-0203–M-0206 complete 2026-12-29 (`24ddf7c1c`); M-0207 decisions answered 2026-12-29 | [`phase-23/`](docs/src/roadmap/phase-23/README.md) |
| ♾️ **Phase 999** — Refactoring Taskforce (continuous) | a structural cleanup without behaviour change at the end of every development cycle and before every versioned release | ♾️ continuous; set-up and cycle 1 done 2026-10-19 (63 → 0 files over 500 lines of code, still 0 on 2026-10-25); cycle 2 not started | [`phase-999/`](docs/src/roadmap/phase-999/README.md) |

Each phase folder holds a README with that phase's checklist (mirrored from the sections below, which are canonical) and its milestone files.

---

## 🏗️ Phase 0: Foundation & Documentation Infrastructure
*Goal: Establish the project skeleton, workspace, and documentation pipeline.*

*Status 2026-10-25: all items done. The repository is hosted (github.com/louisgoodnews/opts) and the book is live at https://louisgoodnews.github.io/opts/ (`deploy-docs.yml` green since 2026-10-13). ADR-0002 is dated 2026-10-04.*

Note: **📦 Workspace Setup** *(`cargo check --workspace --offline` passes, verified 2026-10-04)*
  - [x] Initialize Cargo workspace with `opts-core`, `opts-bevy`, `opts-sim`, `opts-tools`, `opts-utils`, and `opts-game`. *(Annotation 2026-10-10: `opts-utils` and other placeholder crates were removed in `07de1b0`; the workspace now has bevy, catalogue, cli, core, game, gui, logging, sim, tools.) (Status sync 2026-10-25: 17 members — benchmark, bevy, catalogue, cli, core (facade), game, gui, hardware, importer, l10n, logging, model, omsi, sim, tools, traffic, types.)*
  - [x] Configure root `Cargo.toml` with shared dependencies and build profiles.
- [x] **📚 Documentation Pipeline** (`9d41deec`)
  - [x] Set up `mdBook` in the `docs/` directory. *(`docs/book.toml` was a 0-byte file until M-0007; `mdbook build docs` succeeds locally with mdbook 0.5.4, verified 2026-10-25, warnings only)*
  - [x] Configure `SUMMARY.md` to outline the entire project.
  - [x] Set up GitHub Actions to build and deploy `mdBook` to GitHub Pages on push. *(workflow `deploy-docs.yml` present; triggers on `main` and `master`; green on GitHub since 2026-10-13)*
  - [x] Configure GitHub Pages and verify the live site updates (live at https://louisgoodnews.github.io/opts/, verified 2026-10-25).
Note: **⚖️ Project Governance**
  - [x] Add `LICENSE` (MIT/Apache-2.0 dual license).
  - [x] Add `CONTRIBUTING.md` and `CODE_OF_CONDUCT.md`.
  - [x] Create `docs/src/adr/` for Architecture Decision Records.
  - [x] Write ADR-0001: "Why Bevy and Rust?"
  - [x] Write ADR-0002: "Clean-Room Reverse Engineering Policy" (Crucial for legal safety).
Note: **📖 Core Documentation**
  - [x] Write `docs/src/introduction.md` and `docs/src/vision.md`.
  - [X] Write `docs/src/glossary.md` (OMSI terms, Bevy terms, transit terminology).
- [x] **📋 Milestone file** — [M-0000](docs/src/roadmap/phase-0/M-0000.md) (🟢 complete 2026-10-25: Pages live) (file: `9d8771ad`)

---

## 📝 Phase 1: OMSI Format Specification (The "Docs-First" Phase)
*Goal: Completely document the OMSI 2 file formats and asset pipeline before writing a single Rust parser. This phase produces the specification that `opts-core` will implement.*

*Status 2026-10-25: every planned format is drafted; 20 pages are 🟢 Specified (o3d, x, sco, sli, lists, texture-cfg, org, money, humans, zug, bus, model_cfg, paths_cfg, passengercabin_cfg, sound_cfg, hof, osc, varnamelist, const, setvars) and 23 remain 🟡 Draft (among them tiles, global-cfg, timetables, textures, cfg, misc-types). Clean-room method unchanged: no executables inspected.*

Note: **📄 Text Config Formats** — drafted *(parsers are hand-written; `nom` is declared in the workspace but unused)*
  - [x] [`formats/text/sco.md`](docs/src/formats/text/sco.md), [`sli.md`](docs/src/formats/text/sli.md) + [corpus audit](docs/src/formats/text/sco-sli-audit.md) (47 undocumented `.sco` keywords, misspelled aliases, BOM/encoding findings).
  - [x] [`formats/text/vehicles/bus.md`](docs/src/formats/text/vehicles/bus.md), [`cfg.md`](docs/src/formats/text/cfg.md), model/paths/passengercabin/sound configs.
  - [x] [`formats/text/vehicles/hof.md`](docs/src/formats/text/vehicles/hof.md), [`osc.md`](docs/src/formats/text/vehicles/osc.md), [`varnamelist.md`](docs/src/formats/text/vehicles/varnamelist.md), [`const.md`](docs/src/formats/text/vehicles/const.md) + [vehicle-side corpus audit](docs/src/formats/text/vehicles/vehicle-corpus-audit.md) (UTF-16 hofs, undocumented `$` functions, duplicate varlist names).
  - [x] [`formats/text/org.md`](docs/src/formats/text/org.md): number/registration lists.
  - [x] [`formats/text/misc-types.md`](docs/src/formats/text/misc-types.md): `.ovh`, `.hum`, `.cti`, `.oft`, `.otp`, `.owt`, `.oop`, `.olf`, `.ocu`, `.zug`, `.amf`, `.rdy`, backups.
  - [x] [`formats/text/texture-cfg.md`](docs/src/formats/text/texture-cfg.md): `*.bmp.cfg` surface/moisture/puddle properties.
Note: **🗺️ Map & Scenario Files** — drafted
  - [x] [`formats/map/global-cfg.md`](docs/src/formats/map/global-cfg.md): `global.cfg`, `laststn.osn`, `.dsc` (UTF-16LE pitfall).
  - [x] [`formats/map/tiles.md`](docs/src/formats/map/tiles.md): `tile_<x>_<y>.map` (object/spline records), `.terrain` height grid, `.water`, `.LM.bmp`, `.prt`, `.hole`, `.surf`.
  - [x] [`formats/map/lists.md`](docs/src/formats/map/lists.md): AI lists, unscheduled traffic, parked/human/driver/registration lists, holidays, time zone, signal routes.
  - [x] [`formats/map/timetables.md`](docs/src/formats/map/timetables.md): `Chrono.cfg`, `.ttl`, `.ttp`, `.ttr`, bus stops, station links.
Note: **🔢 Binary Formats** — 🟢 Specified *(parsers are hand-written; `binrw` is declared but unused)*
  - [x] [`formats/binary/o3d.md`](docs/src/formats/binary/o3d.md) + [chunk reference](docs/src/formats/binary/o3d-chunks.md): layout confirmed on 165,695 of 165,750 non-empty files; field semantics and coordinate space confirmed by mutation testing [M]. 🟢 Specified.
  - [x] Annotated hex breakdown of a simple `.o3d` (self-authored sample in `o3d.md`).
  - [x] [`formats/binary/x.md`](docs/src/formats/binary/x.md): legacy DirectX `.x` (text and binary variants); frame matrix, material ref, and quad triangulation confirmed by mutation testing [M]. 🟢 Specified.
Note: **🔊 Format inventory & audio analysis** — [`formats/inventory.md`](docs/src/formats/inventory.md) (619,821 files, 122 extensions, coverage per extension), full [`.wav` analysis`](docs/src/formats/wav.md) (42,375 files: variants, chunks, robustness findings, config references) and nine small stubs (`.dat`, `.xsli`, `.itx`, `.ipr`, `.kyb`, `.kennz`, `.html`, `.off`, `.sichtbar`/`.unsichtbar`) (2026-10-04)
Note: **🌐 Community cross-check** — [`formats/community-crosscheck.md`](docs/src/formats/community-crosscheck.md): reconciles the drafts with the public OMSI community wiki (facts only, CC BY-SA attribution); resolves several open questions (`$msg`, `[rendertype]`, surface types 0–16, `.surf`) and records conflicts (`[matl_alpha]` value distribution differs from `sco.md`, UTF-16 hofs, keyword case).
Note: **🌐 Wiki Cross-Check & Spec Overhaul** — milestone [M-0006](docs/src/roadmap/phase-1/M-0006.md) (complete 2026-10-04; 31 pages, 19 specs updated)
Note: **🕳️ Documentation Gap Closure** — from [`formats/gap-analysis.md`](docs/src/formats/gap-analysis.md) (all complete 2026-10-04)
  - [x] [M-0008](docs/src/roadmap/phase-1/M-0008.md) Script Reference — predefined variables and callbacks (`program/`), script sets, scenery scripts, manual review
  - [x] [M-0009](docs/src/roadmap/phase-1/M-0009.md) Repaint System — `.cti` / `[CTC]` chain
  - [x] [M-0010](docs/src/roadmap/phase-1/M-0010.md) Engine & Environment Configs — `envir.cfg`, weather, scenarios, inputs, `.opl`
  - [x] [M-0011](docs/src/roadmap/phase-1/M-0011.md) Passenger Content — ticket packs, money, fonts
  - [x] [M-0012](docs/src/roadmap/phase-1/M-0012.md) Chrono and Map Variants
Note: **🧪 Mutation-Test Round (needs OMSI)** — binary mesh round complete (2026-10-05); map-side round complete (2026-10-08)
  - [x] Run `CHECKLIST.md` (now also covers the axis prediction in `o3d.md` Addendum 2: Y up, Z longitudinal); folded results into `o3d.md` (Q-004 material groups, Q-005 axes/winding/UV, Q-006 matrix, Q-001–003 header) and `x.md` (Q-X01 frame matrix, Q-X02, Q-X07, Q-X08). Both promoted to 🟢 Specified.
  - [x] Design and execute Mutation Kit 2 for the map & scenery side: `[spline]` field layout and axis order (Q-M02 resolved), `[object]` pitch/roll orientation (Q-M03 resolved), texture fallback chain (`.bmp` $\to$ `.dds` exclusive, Q-TX01 resolved), tile dimensions (Q-M01 confirmed), and alpha blending modes (Q-TX03 confirmed).
Note: **🖼️ Texture Formats** — drafted
  - [x] [`formats/textures.md`](docs/src/formats/textures.md): `.dds` / `.bmp` / `.tga` / `.png` / `.jpg` usage over 202,000 files (A8 ground masks, extension-vs-content mismatches, `.dds` name fallback, RLE TGA, V4/V5 BMP headers). Alpha semantics (Q-TX03) and name resolution (Q-TX01) verified by Mutation Kit 2.
Note: **📐 Coordinate Systems & Math**
  - [x] `docs/src/architecture/coordinates.md`: OMSI's axes/handedness mapped to Bevy (completed 2026-10-05, Q-M01 blocker noted).
- [ ] **✅ Review & Promotion**
  - [ ] Maintainer review of all 🟡 drafts; promote to 🟢 once the high-priority open questions of that spec are resolved.
  - [x] Add the missing index pages referenced by `SUMMARY.md` (`formats/overview.md`, `formats/text/README.md`, `formats/binary/README.md`) — done in M-0007.
  - [ ] Confirm the drafts' provenance sections against [ADR-0002](docs/src/adr/0002-clean-room-policy.md) (clean-room policy).
- [ ] **📚 Only shallowly covered:** `.osn` field meanings (only the `[time]` block is specified and read, M-0070), the purpose of `.rra`/`.surf`/`.prt` caches, and vehicle `.dsc` fragments. Tool files (`.pdn`, `.sfk`, `.blend`, …) and `.dll` plug-ins are intentionally not specified.
- [x] **📚 Format specification milestones** — [M-0001](docs/src/roadmap/phase-1/M-0001.md), [M-0002](docs/src/roadmap/phase-1/M-0002.md), [M-0003](docs/src/roadmap/phase-1/M-0003.md) and [M-0005](docs/src/roadmap/phase-1/M-0005.md) are complete (file: `9d8771ad`)
- [ ] **🚏 Transit data specifications** — [M-0004](docs/src/roadmap/phase-1/M-0004.md) (in progress; all deliverables written incl. GTFS notes `a01ee2a7`; maintainer review of Draft pages open)

---

## ⚙️ Phase 2: `opts-core` Implementation (The Parsers)
*Goal: Implement the Rust code that translates the specifications from Phase 1 into usable data structures.*

*Status sync 2026-10-25: the modules below live in `crates/opts-omsi` since the Phase 13 split (`3f22ff2e`); the `opts_core::formats::*` paths still resolve through the `opts-core` facade. Later parsers (hof, timetable, chrono, humans, envir, weather, ticketpack, trains, `.osn`, AI lists, …) were delivered under Phase 4 and later milestones.*

- [x] **💾 Binary Mesh Parsers** — [M-0013](docs/src/roadmap/phase-2/M-0013.md) & [M-0016](docs/src/roadmap/phase-2/M-0016.md) (`663d7e2b`)
  - [x] `.o3d` 3D mesh parser (`opts_core::formats::o3d`)
  - [x] `.x` legacy DirectX mesh parser, text and binary (`opts_core::formats::x`) — [M-0016](docs/src/roadmap/phase-2/M-0016.md)
  - [x] Clean-room mutation fixtures integration tests (`t01`–`t07`, `t10`–`t12`)
- [x] **📝 Vehicle & Operational Data Parsers** — [M-0014](docs/src/roadmap/phase-2/M-0014.md) (`c0095781`)
  - [x] `.bus` vehicle manifest parser (`opts_core::formats::vehicles::bus`)
  - [x] `paths.cfg` passenger paths parser (`opts_core::formats::vehicles::paths`)
  - [x] `.org` registration & fleet lists parser (`opts_core::formats::org`)
  - [x] `Money/<pack>/*.cfg` currency denominations parser (`opts_core::formats::money`)
- [x] **📐 Model Configuration Parser** — [M-0017](docs/src/roadmap/phase-2/M-0017.md) (`7da3a2aa`)
  - [x] `model.cfg` vehicle rendering manifest parser (`opts_core::formats::vehicles::model`)
  - [x] LOD tiers, viewpoint camera masks, interactive click events, variable-driven animations, and material modifiers
- [x] **🗺️ World & Scenery Parsers** — [M-0015](docs/src/roadmap/phase-2/M-0015.md) (`438d6225`)
  - [x] Scenery object parser (`opts_core::formats::scenery::sco`)
  - [x] Spline profile parser (`opts_core::formats::scenery::sli`)
  - [x] Map manifest parser (`opts_core::formats::map::global`)
  - [x] Tile layout parser (`opts_core::formats::map::tile`)
  - [x] Binary height grid (`.terrain`) and water level (`.water`) parsers (`opts_core::formats::map::{terrain, water}`)


---

## 🎨 Phase 3: `opts-bevy` Integration (The Visuals)
*Goal: Bridge the gap between `opts-core` data and Bevy's ECS and rendering pipeline.*

- [x] **📥 Bevy Asset Loaders & Mesh Bridge** — [M-0018](docs/src/roadmap/phase-3/M-0018.md) (`662ff481`)
  - [x] Implement custom `AssetLoader` for `.o3d` files.
  - [x] Implement custom `AssetLoader` for `.x` files (discovered in M-0016).
  - [x] Implement custom `AssetLoader` for `.sco` and `.sli` files (`OptsSceneryPlugin`).
  - [x] Register the loaders with the `AssetServer` via `OptsMeshPlugin` and `OptsSceneryPlugin`.
  - [x] Mesh Conversion Bridge: convert `opts_core::formats::o3d::O3d` and `XMesh` to Bevy `Mesh` primitives with left-to-right handed coordinate conversion ($Z \to -Z$, winding inversion).
- [x] **🔄 Coordinate Conversion Systems** — [M-0020](docs/src/roadmap/phase-3/M-0020.md) (`14e9d431`)
  - [x] Write systems to convert OMSI Z-up coordinates to Bevy Y-up coordinates.
  - [x] Implement camera preset projection bridge for vehicle view definitions (`[add_camera_driver]`, etc.) (`camera_preset_to_bevy_transform`) (M-0020)
- [x] **🌟 Rendering OMSI Assets & Material Bridge** — [M-0019](docs/src/roadmap/phase-3/M-0019.md) (`ba0339e8`)
  - [x] Implement texture format sniffing and decoding for `.dds`, `.bmp`, `.tga`, `.png`, `.jpg`.
  - [x] Implement custom `AssetLoader` for `.dds` textures in `opts-bevy`.
  - [x] Create Bevy `StandardMaterial` assets from parsed OMSI `Material` and `XMaterial` properties.
  - [x] Spawn parsed `.sco` objects as Bevy entities with `Mesh` and `Transform` components (`spawn_scenery_object`).
- [x] **🎨 Material Design 3 GUI Widget Library (`opts-gui`)** — [M-0021](docs/src/roadmap/phase-3/M-0021.md) (`0d621422`)
  - [x] Implement token architecture (`theme/`, `tokens/`) with WCAG 2.1 AA luminance contrast verification.
  - [x] Implement layout builders: `StackBuilder`, `RowBuilder`, `GridBuilder`.
  - [x] Implement Tier 1 components: `Button`, `Label`, `Icon`, `Card`, `Divider`, `TextField`, `Checkbox`, `Switch`, `Radio`.
  - [x] Implement advanced components: `Combobox`, `Notebook`, `Toast`, `Toplevel`, `Treeview`, `DateSelect`, `DateTimeSelect`.
  - [x] Implement interaction & focus navigation system (`Focusable`, `FocusEvent`, `FocusPlugin`).
  - [x] Build comprehensive interactive gallery application (`examples/gallery.rs`).
Note: **🎓 Tutorials & Examples**
  - [x] Write `docs/src/tutorials/first-sco.md`: "Loading a single OMSI scenery object in Bevy."
  - [x] Write `docs/src/tutorials/first-bus.md`: "Loading a full OMSI bus model with textures."
  - [x] Create runnable `examples/` in the `opts-bevy` crate matching the tutorials (`load_sco.rs`, `load_bus.rs`).

---

## 🚌 Phase 4: `opts-sim` & `opts-game` (The Simulation)
*Goal: Build the actual public transport simulation logic and the main executable.*

- [~] **🗺️ World & Map Loading** — [M-0024](docs/src/roadmap/phase-4/M-0024.md) & [M-0025](docs/src/roadmap/phase-4/M-0025.md)
  - [x] Document the architecture of the map streaming system (`docs/src/architecture/map-streaming.md`). *Done 2026-10-13: written from the code as it runs; limits L1-L8 and open questions Q-MS-01..05 listed.* 🔴 The code already exists without it (critical review 2026-10-11 F-012); write it before further world-loading work.
  - [~] Implement tile grid paging and async chunk streaming coordinator in `opts-game` and `opts-bevy` (M-0024 — traces to F-018). *Paging runs in `opts-game` (`stream_world_tiles`, time-budgeted resumable build since M-0089); async jobs and the `opts-bevy` module are open.*
  - [~] Implement terrain elevation mesh generation and water plane systems from `.map.terrain` and `.map.water` (M-0025 — traces to F-018). *Terrain mesh, carve, layered ground, water with depth tint and the specification ([terrain-rendering.md](docs/src/architecture/terrain-rendering.md), 2026-10-19) done; every painted `[groundtex]` layer blended since 2026-10-25 (`9aadcf56`); normal stitching across tile borders in code since `1336008b` (OPTS-071), with a two-tile test; open: one height service for the game, the screenshot check of the seam (Q-TR-01), wave displacement.*
- [~] **🛞 Vehicle Physics & Control** — [M-0022](docs/src/roadmap/phase-4/M-0022.md) & [M-0023](docs/src/roadmap/phase-4/M-0023.md)
  - [x] Document the vehicle physics model in `docs/src/simulation/vehicle_physics.md`.
  - [x] Implement kinematic/dynamic vehicle movement in `opts-sim`.
  - [x] Implement Bevy ECS bridge plugin in `opts-bevy` connecting `VehicleSimulation` state to entity `Transform` and wheel mesh rotation. (M-0023)
  - [x] Script VM (compiles all 6,062 corpus scripts; 1,216 scripted vehicles load and run) wired to the vehicle through a passive and an active Bevy bridge — OMSI Script Stack VM (`.osc`) and dynamic variable table system in `opts-sim` ([M-0026](docs/src/roadmap/phase-4/M-0026.md) — traces to F-008, F-019).
  - [~] Map OMSI script variables (`.osc`) to Bevy systems for lights, doors, and indicators — animation, `[visible]`, interior lights, `Spot_Select` headlights, light maps, `keyboard.cfg` key triggers and `[mouseevent]` hot-spots done; vehicle night maps (2026-10-25) and `[light_enh_2]` done; in-game screenshot check open; `delay` damping done 2026-10-30 (`crates/opts-bevy/src/vehicle_anim.rs:22`, `vehicle_anim/delay_tests.rs`) ([M-0045](docs/src/roadmap/phase-4/M-0045.md)).
  - [~] AI road traffic — [M-0049](docs/src/roadmap/phase-4/M-0049.md): research and plan ([`ai-traffic.md`](docs/src/architecture/ai-traffic.md)), AI list parsers and the `opts-traffic` crate (lane graph, car following, spawning helpers) done; traffic runs in the game (IDM lane following, speed limits and density rules, signals, conflict zones, right of way, lane changes, trailer chains); scheduled AI done in M-0112 (2026-10-23), depth work in M-0111; debug overlay reopened 2026-11-15 (owner decision): the F10 panel shows the traffic and scheduled-AI stats and the lane under the vehicle (`crates/opts-game/src/in_game/omsi_world/overlay.rs:125`, registered in `crates/opts-game/src/in_game/mod.rs:297`), and F11 draws the lanes with successor arrows and Shift+F11 the agent ids (`crates/opts-world-load/src/traffic/lane_overlay.rs`; commit `769812d8`, merged `3b20d597`); `traffic.*` methods beyond `traffic.scheduled`, `traffic.dump` and `traffic.set_density` (`control_scheduled.rs:12`), `[splinehelper]` arms, script-driven driving and calibration open.
  - [x] Sound engine in `opts-bevy` (2026-10-20): clips, emitters, voice budget, distance fading, listener, buses with the Audio settings, `audio.*` protocol ([M-0027](docs/src/roadmap/phase-4/M-0027.md), [audio-system](docs/src/architecture/audio-system.md)).
  - [~] Sounds of scenery objects and splines ([M-0139](docs/src/roadmap/phase-4/M-0139.md)), of AI traffic ([M-0140](docs/src/roadmap/phase-4/M-0140.md)), then the player's vehicle: engine RPM and pneumatic pressure to spatial audio ([M-0102](docs/src/roadmap/phase-4/M-0102.md)); first slices 2026-10-20, AI doors/horn/second unit 2026-10-24; announcements, `Snd_*`, force feedback, brake squeal open.
  - [x] Interior rattling ([M-0146](docs/src/roadmap/phase-4/M-0146.md), 2026-10-26): the road textures' unevenness (`.surf` height maps, else the surface type) shakes the body on its springs, `A_Trans_Z` reaches the vehicles' rattle scripts.
- [~] **🎛️ Vehicle Controls and Systems** — [M-0141](docs/src/roadmap/phase-4/M-0141.md) — requested 2026-10-20; 2026-11-23: `vehicle-controls` (`97eb526c`) and `dashboards` (`c8bd5ee5`) merged.
  - [~] The driver's workplace works: electrics, engine start procedure per vehicle, lights, doors, heating, wipers and every dashboard control with a function; a start-procedure test per reference vehicle (Citybus 530, MAN NL/SD200/NG272 and BRT C2 start from cold since 2026-10-20, the Luzern VBL Citybus, Valiant 7000 and MB C2 BVG families since 2026-10-25, then the TH Überlandbus, Studio Polygon Lite, Citybus S31x and others; all 948 installed buses reach drive readiness (the last, the MB O530 GDH serial hybrid, since 2026-10-25); dashboard displays: printers, VDV display and the HH109 EFAD LCD work since 2026-10-25, NG272/HH109 destination boards show line and destination (`fb1b9910`, `5adadbdc`; visual acceptance open)).
  - [~] Articulated buses — trailing segments follow the leader kinematically, the joint angle reaches the scripts, bellows are skinned ([spec](docs/src/architecture/articulation.md), M-0022 addendum 2026-10-11); one serialisable consist state, consist mass and β/γ in the fixed step done 2026-10-14 (M-0053 Parts 1–3), AI trailer chains done, β limits verified and tested 2026-10-31; trailer-front seam: yaw (`17473f64`), render pivot (`914edeec`) and sim origin elevation (`3f614abe`) are on `master`, the seam is unverified across angles and speeds, pitch and roll are open (OPTS-075; no issue file exists for the old OPTS-011 and OPTS-037 references); `[couple_front]` and parked trailers open (no data path found) — [M-0053](docs/src/roadmap/phase-4/M-0053.md) (critical review 2026-10-11 F-002, F-003).
- [~] **🚶 Pedestrians** — [M-0050](docs/src/roadmap/phase-4/M-0050.md): walking pedestrians on footpath lanes with gait animation done ([design](docs/src/simulation/pedestrians.md)); `[trafficdensity_passenger]` applied; stops and boarding through M-0101 (first slice 2026-10-21); crossings/signals, holidays and LOD open; walkers keep to the right of their lane since 2026-10-29, a reaction between walkers is open.
- [~] **🎮 The Game Binary** *(status corrected 2026-10-11, critical review F-014)*
  - [x] Assemble `opts-game/src/main.rs` by adding the `opts-bevy` and game plugins to the Bevy `App` (`crates/opts-game/src/app.rs:129-130`); `opts-sim` is Bevy-free and has no plugin.
  - [~] Implement the main menu, loading screens, and basic HUD — menu (`menu/`), new-game screen, loading pipeline and in-game HUD exist; Load game opens the saves overlay (M-0069); Credits are a tab of Help (OPTS-082).
- [x] **📦 Delivered outside milestones (reconciled 2026-10-10, [M-0037](docs/src/roadmap/phase-4/M-0037.md))** — shipped after M-0023 without their own milestone; no earlier status changed. (`3405f4fe`)
  - [x] Workspace modularisation, `opts-catalogue` (map/vehicle catalogue) and `opts-logging` — `07de1b0`, [report](docs/src/meta/modularization-2026-10-09.md).
  - [x] Real OMSI asset loading, tile streaming (`stream_world_tiles`), terrain mesh, data-driven sky, layered ground shader, spline attachments, camera system, humans/ego perspective — `69e94b2`, `780cae4` (crates `opts-bevy`, `opts-game`).
  - [x] Map, scenery, humans and envir parsers; `.o3d`/`.x` robustness; scrambled-mesh decoder (partial, see [M-0038](docs/src/roadmap/phase-4/M-0038.md)) — `438d622` (`opts-core`).
  - [x] F1 reporting and GUI modal/text area/fonts — `f5dfd38`, [report](docs/src/meta/f1-reporting-2026-10-10.md).
  - [x] Startup OMSI-installation check with folder dialog and saved path (`a68ad63`); parked vehicles from `car_park` markers and vehicle-model scenery objects (`304856e`); repaint discovery from `.bus`/`model.cfg`/`.cti` (`c00c3fc`); scrambled-mesh decoder keeps all triangles and infers UV jitter (`c00c3fc`); map-list scrolling, back buttons, absolute-height crossings (`5c752fe`).
  - [x] Control protocol and hot reload — M-0043 (see Phase 5); spline road/terrain fix — `2816806`, [bug report](docs/src/meta/bugs/f17228d9-3bc0-4830-8f25-3bc9465f63d2_2026-10-10_16-44-31-spline-winding.md).
- [ ] **🧾 Audit-Driven Work (audit 5037f89a, 2026-10-10)**
  - [x] Reconcile roadmap, phase pages and board with work shipped since M-0023 — [M-0037](docs/src/roadmap/phase-4/M-0037.md) (F-019, F-023).
  - [x] Complete scrambled-mesh decoding: async decoding, deterministic parameters, cache policy, generator research — [M-0038](docs/src/roadmap/phase-4/M-0038.md) (F-001, F-003, F-014, F-017). (exact decoding 2026-10-16, `c3d10946`; heuristic decoder retired, `a17ac313`)
  - [x] Render `[texttexture]` text on signs, stops and displays — [M-0039](docs/src/roadmap/phase-4/M-0039.md) (F-002).
  - [~] Script-driven animation, lights and doors (all but the in-game screenshot check done; `delay` damping done 2026-10-30) — [M-0045](docs/src/roadmap/phase-4/M-0045.md).
  - [ ] World loader extraction — [M-0046](docs/src/roadmap/phase-4/M-0046.md).
  - [ ] Extract the world loader into `opts-bevy` and decouple `opts-bevy` from `opts-gui` (OPTS-069: the loader went to `crates/opts-world-load`, not here; `opts-bevy` no longer depends on `opts-gui`; appended to [M-0024](docs/src/roadmap/phase-4/M-0024.md); F-015, F-016).
  - [~] Verify spline-attachment repeaters, fix floating objects, read weather/fog (appended to [M-0025](docs/src/roadmap/phase-4/M-0025.md); F-004, F-007, F-008). — weather/fog read since 2026-10-17, repeater layout measured over the corpus; Rheinhausen floating object and an OMSI check open
- [ ] **🧾 Critical-Review Work (critical review 2026-10-11, [report](docs/src/meta/critical-review-2026-10-11.md))**
  - [x] Host callbacks of the vehicle scripts — timetable, termini, bus stops, tickets, IBIS (`NrSpecRandom` done): destination displays and cabin monitors show their text — [M-0093](docs/src/roadmap/phase-4/M-0093.md) (complete 2026-10-14).
  - [x] Script textures (`[scripttexture]`, `ST*` callbacks) for dash TFTs, tachographs, printers — [M-0094](docs/src/roadmap/phase-4/M-0094.md) (complete 2026-10-14).
  - [~] Articulated vehicle completion: one articulation model with one serialised state in `opts-sim`, consist mass in the longitudinal dynamics, β/γ in the fixed step ([design](docs/src/architecture/articulation-physics.md); scope proposed 2026-10-14), `[couple_front]`, trailers for AI and parked vehicles — [M-0053](docs/src/roadmap/phase-4/M-0053.md) (F-002, F-003). (Parts 1–4 done; `[couple_front]`/parked trailers have no data path, 2026-10-31; trailer-front joint stages 1–3 on `master` 2026-11-17, trailer-end seam not yet verified at all angles; yaw, render pivot and sim elevation fixed on `master` by `17473f64`, `914edeec` and `3f614abe` (2026-11-18), pitch and roll seam checked by transform tests within 0.2° on 2027-01-02, OPTS-075; the in-game check is open). 2026-11-23: seam sweep passes on master (`6ab7ff80`).
  - [~] Move traffic, pedestrian, articulation and repaint loading out of `opts-game` with the world loader (partly: the code now sits in `crates/opts-world-load` (traffic, pedestrians, vehicle segments) and the `opts-repaints` crate, not in `opts-bevy`; appended to [M-0046](docs/src/roadmap/phase-4/M-0046.md); F-009).
- [x] **🗺️ Tile Loading Controls** — [M-0080](docs/src/roadmap/phase-4/M-0080.md) — ✅ done 2026-10-29 (`314362d3`)
  - [x] *Load all tiles on start* (force-loaded and kept resident), exposed in the wizard summary; *Tile radius* around the centre tile with a hardware-derived default (R-20, R-21). — done 2026-10-29 (settings, live streaming and `scene.tiles` 2026-10-18; wizard switch with estimate, memory guard and "Automatic (currently N)" 2026-10-29).
- [x] **🎥 Viewpoint Editor** — [M-0084](docs/src/roadmap/phase-4/M-0084.md) — ✅ done 2026-10-29 (`9d377b13`)
  - [x] Shift + Tab (Tab until 2026-10-22) opens an editor in the driver's view (height, X/Y/Z, FOV), saved per vehicle or per model; `graphics.default_fov`; Shift + Space resets each view (R-26, R-33). Export and import of viewpoints through `camera.viewpoint.export` / `.import` (2026-10-29).
- [x] **🌀 Tile Streaming Performance** — [M-0089](docs/src/roadmap/phase-4/M-0089.md) (`48720cb7`)
  - [x] Measure where the frame time goes at tile borders, rank and implement the improvements (R-32, R-36). (complete 2026-10-18: no frame above 50 ms, worst 36.9 ms on Berlin-Spandau)
- [x] **🚌 Script rig and callback safety net** — [M-0096](docs/src/roadmap/phase-4/M-0096.md) (`037cfb04`)
- [x] **🚌 Route, timetable and IBIS data layer** — [M-0099](docs/src/roadmap/phase-4/M-0099.md) (`318b2fbd`); the bus-stop display shows the next departures from the timetable (`f16375bc`, decision 0037; the display on screen is open for a game run)
- [x] **🚌 Consist script state: part engines, script share and control cables** — [M-0098](docs/src/roadmap/phase-4/M-0098.md) (`23916c4c`)
- [~] **🚌 Script chain and course geometry** (proposed 2026-10-14; M-0097 implemented, M-0100/M-0101/M-0102 first slices, M-0103 started through M-0112 (2026-11-26 code check: near-vehicle scripts wired as a cap on car following; the kinematic model is a census check; open: gate tests, scheduled listed vehicles, inert .ovh entries, in-game criteria), M-0105 code written 2026-11-26 (deliverables 3 to 5, 6 partial; not compiled or tested)) — [M-0097](docs/src/roadmap/phase-4/M-0097.md) physics contract, [M-0100](docs/src/roadmap/phase-4/M-0100.md) script textures, [M-0101](docs/src/roadmap/phase-4/M-0101.md) doors, passengers, tickets and cash, [M-0102](docs/src/roadmap/phase-4/M-0102.md) sound events and force feedback, [M-0103](docs/src/roadmap/phase-4/M-0103.md) AI scripts near the player, [M-0105](docs/src/roadmap/phase-4/M-0105.md) course geometry (research)

---

## ⚡ Phase 5: Tooling, Performance & Optimization
*Goal: Profile, benchmark, and optimize engine throughput, and provide developer CLI inspection utilities.*

- [ ] **⚡ Performance & Optimization** — [M-0028](docs/src/roadmap/phase-5/M-0028.md) & [M-0029](docs/src/roadmap/phase-5/M-0029.md)
  - [x] Implement Criterion microbenchmark suite in `opts-benchmark` for format parsers and vehicle physics step ([M-0028](docs/src/roadmap/phase-5/M-0028.md); text parsers (tile, scenery object, bus manifest, `global.cfg`, `model.cfg`), the plain `.o3d` path and the physics step done 2026-10-29; `.sli`, `.o3d` v7/32-bit/keyed, text `.x` and the regression check `scripts/bench_compare.py` done 2026-11-05).
  - [x] Document LOD (Level of Detail), frustum culling, and occlusion strategies in `docs/src/architecture/lod-culling.md`. *(2026-11-05: design page with the measured costs, per-part shadow culling, terrain LOD, `VisibilityRange` and occlusion options and the order of work.)*
  - [~] Implement distance-based dynamic LOD mesh switching and shadow culling in `opts-bevy` (M-0029). *Scenery `[LOD]` bands, view, shadow, light and detail distance settings live (2026-10-20/24); tile mesh LOD open.*
  - [~] Implement async background asset streaming to prevent frame drops during tile boundary crossings. (time-budgeted, resumable tile build, [M-0089](docs/src/roadmap/phase-4/M-0089.md) steps 1–2, 2026-10-18).
- [ ] **🧰 Developer CLI Tooling** — [M-0030](docs/src/roadmap/phase-5/README.md)
  - [ ] Document CLI command specifications in `docs/src/reference/opts-tools.md`.
  - [x] Implement `opts inspect <file>` to validate OMSI asset syntax and detect corrupt files (M-0030). — delivered as `opts-tools inspect <file>...` (`28249ea8`, 2026-10-10).
  - [ ] Implement `opts convert <file> --output <gltf>` to export legacy meshes to standard formats.
- [x] **🎛️ Remote Control & Live Editing** — [M-0043](docs/src/roadmap/phase-5/M-0043.md) (`9758e137`)
  - [x] Design documents and ADRs: [Control Protocol](docs/src/architecture/control-protocol.md), [Hot Reload](docs/src/architecture/hot-reload.md), ADR-0006, ADR-0007.
  - [x] `opts-cli` client, `opts-bevy::control` server and `opts-bevy::hot_reload` ([final report](docs/src/meta/control-protocol-2026-10-10.md)).
- [x] **⬆️ Engine Upgrade** — [M-0044](docs/src/roadmap/phase-5/M-0044.md) (`fb7e0ff8`)
  - [x] Migrate Bevy 0.14 → 0.19.1 (done in one step; see [M-0044](docs/src/roadmap/phase-5/M-0044.md)).
- [x] **⬆️ Bevy 0.20** — [M-0047](docs/src/roadmap/phase-5/M-0047.md) (plan: [strategy](docs/src/architecture/bevy-0-20-dlss.md)) (`178b166c`)
- [ ] **🎞️ DLSS upscaling (optional feature)** — [M-0048](docs/src/roadmap/phase-5/M-0048.md)
- [x] **🧹 Audit-Driven Hardening (audit 5037f89a, 2026-10-10)** (`f2004274`)
  - [x] Code-quality debt (rustdoc, panics, fixtures, stubs, Bevy bundle links and file splits done — 0 files over 500 lines of code; function splits and `SystemParam` grouping done by M-0150; done 2026-11-05): size limits, panics in library code, stubs, rustdoc — [M-0040](docs/src/roadmap/phase-5/M-0040.md) (F-005, F-006, F-009–F-012).
  - [x] Documentation repair and developer switch reference — [M-0041](docs/src/roadmap/phase-5/M-0041.md) (F-013, F-018, F-020–F-023).
  - [x] CI and toolchain hardening (done 2026-11-05; running on GitHub since 2026-10-13; every job green since 2026-10-25, the Windows test failures were test assumptions about line ends, letter case, Unix paths and timing; `binrw` removed and `cargo-deny-action` added 2026-10-28; broken-link proof done 2026-10-30): link check, mdBook build, toolchain pin, Windows job — [M-0042](docs/src/roadmap/phase-5/M-0042.md) (F-024–F-026).
- [x] **🧾 Critical-Review Work (critical review 2026-10-11, [report](docs/src/meta/critical-review-2026-10-11.md))** (`0b35a6d9`)
  - [x] 🟡 GitHub hosts the repository (2026-10-24), CI runs on every branch, commits can be gated on the staged tree (`scripts/install-hooks.sh`); Pages deploys and the site is live; `ci.yml` fully green since 2026-10-25; the remote broken-push proof is done (2026-10-30, run 41105973084); done 2026-11-05 — [M-0052](docs/src/roadmap/phase-5/M-0052.md) (F-001, F-018, F-019, F-020).
  - [x] Stop the size and lint-allow growth: fail CI on new size violations (file/function/inline-test/allow ratchets in `local-ci.sh`, `pre-commit` and `ci.yml` since 2026-10-28, M-0125/M-0147), group load-job parameters (done: 0 signature allows since M-0150, 2026-10-30), fix stale Bevy rustdoc links (done, `3c760f73`) (appended to [M-0040](docs/src/roadmap/phase-5/M-0040.md); F-005–F-007).
  - [x] Decide and execute the `bevy-0.20` → `master` merge (appended to [M-0047](docs/src/roadmap/phase-5/M-0047.md); F-019) — fast-forwarded 2026-10-11.
  - [x] Roadmap copy generator with CI check, crate-graph table, crate guides, README and status reconciliation (done in the review pass; F-011, F-013–F-015, F-017).
- [ ] **🔬 Scenery Object Load Verification** — [M-0054](docs/src/roadmap/phase-5/M-0054.md) (spec: [scenery benchmark](docs/src/architecture/scenery-benchmark.md))
  - [x] Specify the `opts-benchmark` scenery harness: one-tile generated map, one object at a time, off-screen capture, automatic placement/geometry/texture checks, script-effect checks, report format (Phase A).
  - [x] Implement the harness with static checks and calibrate thresholds (Phase B). (done 2026-10-12)
  - [~] Script-effect checks; audio recorded only (Phase C: runtime, scenarios, judgement and tests done 2026-10-12; corpus calibration open).
  - [~] Full corpus run and triage report (Phase D, done 2026-10-12, [triage](docs/src/meta/scenery-benchmark-triage-2026-10-12.md)); fixes by failure category (Phase E: E1 done, E2/E5 fixed without corpus re-run).
- [x] **🛠️ Settings and Configuration through the Control Protocol** — [M-0072](docs/src/roadmap/phase-5/M-0072.md) (`8a337bee`)
  - [x] Reproduce the reported gap; confirm/revert and restart-required handling, batch set, export/import, registry-wide coverage test (R-10).
- [ ] **🧭 Roadmap Adherence and Expansion** — [M-0074](docs/src/roadmap/phase-5/M-0074.md)
  - [~] Drift audit, intake rule and automated consistency checks; gap analysis proposing the next milestones (R-06). (audit and checks done 2026-10-18; regular review moved to M-0119; intake rule open)
- [~] **🖥️ `opts-hardware`** — [M-0081](docs/src/roadmap/phase-5/M-0081.md)
  - [x] Privacy-respecting hardware capability probe crate (no identifiers, no network, auditable field list) and recommendation functions for tile radius, filtering, look, UI scale (R-22). Linux verified; macOS and Windows compile-checked in CI, untested on real hardware.
  - [ ] Report dialog preview with checkbox; GPU benchmark.
- [x] **🧬 Mesh Instancing Research** — [M-0082](docs/src/roadmap/phase-5/M-0082.md) (`0eb7fb87`)
  - [x] Research branch `research/mesh-instancing`: inventory, Bevy mechanisms, prototype, measurements, recommendation (R-23). (merged 2026-10-17; follow-up milestone of report §9 not yet added)
- [x] **🪞 Reflections Research** — [M-0085](docs/src/roadmap/phase-5/M-0085.md) (`6cdbd055`)
  - [x] Research branch `research/reflections`: mirrors, glass, later wet surfaces; prototype, measurements, recommendation (R-27). (merged 2026-10-17; mirrors, glass and wet ground implemented)

---


## 🌐 Phase 6: Modding Ecosystem & Community Content
*Goal: Empower content creators to build, package, validate, and share vehicles, scenery objects, maps, and repaints.*

- [ ] **📦 Modding Infrastructure** — [M-0031](docs/src/roadmap/phase-6/README.md) & [M-0032](docs/src/roadmap/phase-6/M-0032.md)
  - [ ] Specify mod directory layout, virtual filesystem mounting, and load priority rules in `docs/src/architecture/modding-vfs.md` (M-0031).
  - [~] Implement `.cti` repaint manifest parser and runtime livery material switcher in `opts-bevy` (M-0032). *Repaint discovery, selection in the new-game screen, texture replacement at load time and `[setvar]` equipment shipped in Phase 4 (`c00c3fc`, `7f24124`); repaints for AI, parked and depot vehicles shipped 2026-10-17/24 (`0c71c549`, `27112b8f`); the material swap in `opts-bevy` shipped (`1d7224ba`); wiring it into the Alt menu is open under M-0046 (critical review 2026-10-11 F-022).*
- [~] **✏️ Editor Mode** — [M-0051](docs/src/roadmap/phase-6/M-0051.md): S0 specs revised under ADR-0059/0060 and merged; Sprint 3 (project and journal, S3) started 2026-12-10; Sprint 1 started 2026-12-09 by the owner's decision ([docs/decisions/0062](docs/decisions/0062-editor-s1-start-and-loader-home.md)): native tile types, one-tile importer and `opts-edit` skeleton ([docs/src/editor](docs/src/editor/README.md)); implementation phases E1–E6 open.
- [ ] **📜 Script Generator & Visual Script Editor** — specification in [docs/src/architecture/script-generator.md](docs/src/architecture/script-generator.md), derived from [vehicle-scripts-route.md](docs/src/architecture/vehicle-scripts-route.md): a typed vehicle specification (mass, wheel radius, torque curve, gear ratios, brake force, doors, lights …) becomes a default script set (`.osc`, `*_constfile.txt`, `*_varlist.txt`, `.bus` script block) written to the OPTS export folder, validated by the VM and a headless rig, and edited visually.
  - [ ] [M-0092](docs/src/roadmap/phase-6/M-0092.md) `opts-script_engine`: the script runtime (lexer, compiler, VM, headless rig) as a Bevy-free crate; `opts-sim::script` re-exports it. A headless rig already exists as the `opts-bevy` example `script_rig` (M-0096).
  - [ ] [M-0055](docs/src/roadmap/phase-6/M-0055.md) `opts-script_editor`: `VehicleSpec`, subsystem generators with original templates, export writer, validator, `opts-tools script gen|validate`, presets (city bus, articulated bus, tram).
  - [ ] [M-0056](docs/src/roadmap/phase-6/M-0056.md) `opts-visual_script_editor`: spec forms, generated-file viewer, live rig plots, subsystem graph, export; embedded in the editor mode's vehicle workspace.
- [ ] **📘 Creator Documentation & Tooling** — [M-0033](docs/src/roadmap/phase-6/README.md)
  - [ ] Author `docs/src/modding/overview.md` and `docs/src/modding/asset-pipeline.md`.
  - [ ] Author vehicle and map creation guides for content authors.
  - [ ] Implement mod package validation linter in `opts-tools` (M-0033).

---

## 🚀 Phase 7: Release & Cross-Platform Distribution
*Goal: Package, validate, and distribute production-ready binaries of OPTS across Linux and Windows platforms.*

- [ ] **⚙️ Release Engineering** — [M-0034](docs/src/roadmap/phase-7/README.md)
  - [ ] Configure multi-platform GitHub Actions release matrix for Linux (`x86_64-unknown-linux-gnu`) and Windows (`x86_64-pc-windows-msvc`) (M-0034 — traces to F-017).
  - [ ] Implement automated release workflow generating compressed binary packages with SHA-256 checksums.
- [ ] **📖 User Documentation & Settings UI** — [M-0035](docs/src/roadmap/phase-7/README.md)
  - [ ] Author end-user installation, controls, and troubleshooting manuals (`docs/src/user/`).
  - [x] In-game settings dialog for graphics preferences: delivered by the settings page of M-0063 (2026-10-12); audio volume appears with M-0027.
  - [ ] Input rebinding (M-0035): the *Controls* page shows it as "Feature not available yet!"; the keyboard part moved to [M-0142](docs/src/roadmap/phase-7/M-0142.md).
- [~] **🖱️ Driving with the Mouse** — [M-0143](docs/src/roadmap/phase-7/M-0143.md) — first slice 2026-10-20 (cursor height pedals, width steering, wheel press switches, right click frees the mouse)
- [~] **⌨️ Rebind Every Key** — [M-0142](docs/src/roadmap/phase-7/M-0142.md) — first slice 2026-10-20 (one registry of built-in actions, hints follow the binding, reset); rail keys and per-vehicle-kind layouts 2026-10-22 (26 actions); bus driving keys, cameras, viewpoint editor and pause in the registry 2026-12-05 (`73a747be`); Alt menu and free-camera keys still fixed
- [ ] **🏁 Milestone Release** — [M-0036](docs/src/roadmap/phase-7/README.md)
  - [ ] Publish `v0.1.0-alpha` public release milestone on GitHub Releases (M-0036).

---

## 🖼️ Phase 8: Visual Quality & Realism
*Goal: Make OPTS look like the real world: correctly filtered, sharp textures and colours that follow physical reality, with a vivid default look. OMSI's own appearance is not the reference. Decisions of 2026-10-12: reality as reference, Vivid default, hard limit of 2 minutes of added first-run time. Background: [Texture Quality and Colour](docs/src/architecture/texture-quality.md).*

- [ ] **🔬 Texture Filtering & Measurement Harness** — [M-0057](docs/src/roadmap/phase-8/M-0057.md)
  - [~] Image-metrics tool and scripted A/B run done (`scripts/visual-ab.sh`, five vehicle-relative poses, results outside the repository); reference views on three maps and VRAM figures open.
  - [x] One shared object-texture sampler (trilinear, anisotropy up to 16×, default 16×) with a settings entry (accepted by the project lead 2026-10-25).
- [ ] **🪜 Mipmaps & Derived Cache** — [M-0058](docs/src/roadmap/phase-8/M-0058.md)
  - [x] Mipmap generation for all uncompressed textures (sRGB-correct) at load time and in hot reload (accepted 2026-10-25).
  - [x] Chains for the DXT textures without one (48,217 in the installation) through a derived cache, re-encoded with `texpresso` (done 2026-10-25; Köln: +4 s on the first load, 0.2 s from the cache; far below the 120 s limit, so the budget machinery was dropped).
- [~] **🌿 Foliage & Cutout Coverage** — [M-0059](docs/src/roadmap/phase-8/M-0059.md)
  - [~] Coverage-preserving alpha mips (in place for detected cutouts since M-0058, fixed cutoff 0.5); alpha-to-coverage with MSAA and per-class cutoffs open.
- [ ] **🌞 Realistic Colour & Looks** — [M-0060](docs/src/roadmap/phase-8/M-0060.md)
  - [~] Looks *Vivid* (default), *Natural*, *Bevy default*, live-switchable and persisted (implemented; reviewed 2026-10-25: the effect is too weak and needs expanding; *Natural* equals *Bevy default* until the calibration).
  - [ ] Physically calibrated sun, sky and exposure with cited reference values; reference-surface tests.
- [ ] **🌑 Shadow Quality and Realism** — [M-0091](docs/src/roadmap/phase-8/M-0091.md)
  - [ ] Assess and improve shadows with presets and measurements (R-40); on master: the *Shadows* setting `graphics.shadows` with presets (`c923d2de`, 2026-12-05) and a live *Shadow distance* setting (`4d2a4955`, 2026-10-24). Open: the before/after comparison on three scenes (visual, project lead), the cost per preset and the texture-quality doc.
- [x] **🌳 Trees Move in the Wind** — [M-0144](docs/src/roadmap/phase-8/M-0144.md) — requested by the project lead 2026-10-26 (OMSI's trees are static: an OPTS extension) (`509b43db`)
  - [x] Specification: [vegetation wind](docs/src/architecture/vegetation-wind.md).
  - [x] `[tree]` billboards bend in a vertex stage (shadows included) with the weather's wind; setting `graphics.tree_wind` (2026-10-26).
  - [x] Mesh trees (`.o3d` trunk and foliage cards): phase C, 2026-10-26 (`80990224`); the foliage cards are tagged `WindTree` (`opts-bevy/src/tree_wind.rs`).

---

## 🧭 Phase 9: User Interface & Experience
*Goal: Design and build the user interface of OPTS around evidence-based rules: how it should look, feel and flow, and how it grows without rewrites. Status: design approved 2026-10-12 (decisions D-UI-01 to D-UI-11 answered; unavailable features stay visible with the red text "Feature not available yet!"); implementation in progress. Documents: [phase page](docs/src/roadmap/phase-9/README.md), [ADR-0009](docs/src/adr/0009-ui-architecture.md).*

- [ ] **🧱 UI Foundations** — [M-0061](docs/src/roadmap/phase-9/M-0061.md)
  - [x] Theme foundations (part A, 2026-10-12): dark default with Light, System, Auto (clock) and High-contrast themes; Noto Sans type scale; UI scale 75–200 %, density, layout classes, 1024×640 minimum window; status roles, shadows, motion with reduced motion; accent presets with a contrast guard and RON theme files; one theme for loading screen, HUD and stubs; instrument tokens.
  - [x] Hover/focus/pressed/disabled/error states and keyboard operability in every widget (part B, 2026-10-12, `agent/ui-widgets`).
  - [x] Action layer, UI ids with `ui.tree`/`ui.click` in the control protocol, CI rules (target size, contrast, keyboard traversal), localisation scaffold (2026-10-12).
  - [ ] Open: layer-model section of the design-system page, single bundle-returning builders, first-run UI-scale suggestion.
- [~] **🧭 App Shell & Flow** — [M-0062](docs/src/roadmap/phase-9/M-0062.md) — 🟡 in progress 2026-12-13 (delegated agent decision, not an owner decision): deliverables implemented; acceptance open (two-size goldens, not three; click counts not recorded). Steam detection path and commit corrected in the milestone.
  - [x] Shell part (2026-10-12, `agent/ui-shell`): navigation rail and screen registry, Home with *Continue*, first run, pause overlay, end-of-session summary, Help and About with F1, notifications; stubs and developer copy removed.
  - [x] Four-step *Plan a drive*, honest loading screen, master-detail pattern (wizard part, 2026-10-12, `agent/ui-wizard`); acceptance goldens at three sizes open.
  - [x] Find OMSI 2 through Steam's library configuration (every library, Linux/macOS/Windows) and use it without asking; ask only when Steam does not know it (project lead 2026-10-25, done the same day; Windows registry path untested on real Windows).
- [ ] **⚙️ Settings System** — [M-0063](docs/src/roadmap/phase-9/M-0063.md)
  - [x] Declarative setting registry, generic settings page with search, *Reset* and revert prompt; Graphics, Interface, Content, Gameplay and Advanced pages with real controls; `settings.*` in the control protocol; generated settings reference (2026-10-12).
  - [x] Audio with M-0027 (2026-10-20).
  - [~] Controls: keyboard rebinding through M-0142 (first slice 2026-10-20); gamepad, wheel and per-vehicle controls open (`controls.rebind` still "Feature not available yet!").
- [ ] **🕹️ HUD & In-Game UI** — [M-0064](docs/src/roadmap/phase-9/M-0064.md)
  - [x] HUD from registered widgets and vehicle-type profiles (RON), widget switches in Settings, alerts, 1.5 s camera label, Details dialog, developer panel off by default (2026-10-12, `agent/ui-hud`).
  - [~] Help overlay generated from the controls registry and the player's bindings; *Pause → Vehicle* in place; open: HUD review sign-off and glance-time measurement.
- [ ] **♿ Accessibility, Localisation & Validation** — [M-0065](docs/src/roadmap/phase-9/M-0065.md)
  - [x] Automatic part (2026-10-12, `agent/ui-a11y`): rules over the laid-out UI tree for target size, text size, contrast in every theme and accent, text overflow in the pseudo-locale and German, UI scale 75–200 %, accessible names, gamepad traversal; colour-blind simulation; golden screenshots of fixture content; WCAG 2.2 AA audit with findings (8 fixed); German/English completeness over all tables; language choice at first run.
  - [ ] Moderated usability test (protocol written, **no participants yet**), screen-reader and hardware checks, GPU screenshots, loading screen and report dialog in the matrix (the HUD is in since M-0071).
- [x] **🕗 Start Time Defaults from the Map** — [M-0070](docs/src/roadmap/phase-9/M-0070.md) (`547fec41`)
  - [x] *When* step preselects the time of day from the map's `laststn.osn`, else the device's local time; the date keeps the map default date (decision 2026-10-18); the source is shown (R-07).
- [x] **🗺️ HUD Layout Rework** — [M-0071](docs/src/roadmap/phase-9/M-0071.md) (`f3f60749`)
  - [x] Bottom-left cluster (hints, speed, gear, parking brake, alerts) and a bottom-right mini map (F7) within the HUD registry and UI standards (R-08).
- [x] **📍 HUD Place Label** — [M-0075](docs/src/roadmap/phase-9/M-0075.md) (`f36b04c2`)
  - [x] Replace the hard-coded place string by the entry point name of the active vehicle's spawn; hidden once it has moved away or is despawned (R-12).
- [x] **⏳ Loading Screen Vehicle** — [M-0076](docs/src/roadmap/phase-9/M-0076.md) (`f36b04c2`)
  - [x] Show the selected vehicle (or none) from the first frame; remove the MAN SD77 default (R-13).
- [x] **🌍 Language Packs** — [M-0083](docs/src/roadmap/phase-9/M-0083.md) — ✅ closed 2026-12-21 on owner acceptance (`b15db6f8`)
  - [x] Contributors and AI agents add languages as validated files in the user folder (`<data>/lang/<code>/`); `opts-tools l10n export|check|new|import|stats`; discovery at start and on reload; language list with completeness; `l10n.*` control methods (R-25, 2026-10-13, `feat/language-packs`, [architecture](docs/src/architecture/localisation-packs.md)).
  - [ ] Trial in the running app with a real second language; right-to-left layout and fonts beyond Latin, Greek and Cyrillic.
- [x] **🔎 Searchable Dropdowns & Honest Catalogue Counts** — [M-0086](docs/src/roadmap/phase-9/M-0086.md) (`04fc6a79`)
  - [x] Dropdown menus scroll (R-28, `fix/dropdown-scroll`).
  - [x] Search field in long dropdowns (R-28); catalogue summary with a breakdown by kind (R-24) — `feat/combobox-search`.
  - [x] Scan status chip next to *Scan now*: last scan time, green / yellow / red with documented rules (R-29).
- [x] **🧊 No Blocking Work on the Main Thread** — [M-0088](docs/src/roadmap/phase-9/M-0088.md) (`d0d23acd`)
  - [x] Settings Content page freeze: move catalogue/file-system work off the main thread, audit the UI for more (R-31).
- [x] **🗺️ Per-Map Configuration Profiles and Load Profiler** — [M-0130](docs/src/roadmap/phase-9/M-0130.md) (`2b90f478`)
  - [x] Phase A design (profile scope, TOML store, lifecycle and fallback map → Chrono → global, profiler heuristics, modal); checkpoint; phase B implementation; checkpoint; phase C verification — accepted by the project lead after testing 2026-10-22.
- [x] **🚏 Plan a Drive: Choose a Trip** — [M-0145](docs/src/roadmap/phase-9/M-0145.md) (`c38c1f02`)
  - [x] Optional wizard step *Trip* (the map's player runs departing within the hour on the plan's weekday); the bus starts at the run's first stop and follows the run; `scene.load_map {trip}` (protocol 1.28) — 2026-10-26.

---

## 🧩 Phase 10: Sessions, World Completeness & Vehicle Dynamics
*Goal: Turn the driving demo into a session-based simulator: water and correct content in the world, sessions with several user vehicles that can be saved and restored, and vehicles whose own mass, axles, suspension and brakes are respected by a shared world physics. Status: planned 2026-10-13 from the project lead's [field report](docs/src/quality/field-report-2026-10-13.md); in progress (status sync 2026-10-25: M-0068/69/73/78/106 done, M-0066 complete 2026-12-21, M-0079/M-0138 deferred, M-0104 obsolete). Documents: [phase page](docs/src/roadmap/phase-10/README.md).*

- [x] **🚗 Mesh Fidelity: Vehicles, Parked Cars, Buildings, Lanterns** — [M-0066](docs/src/roadmap/phase-10/M-0066.md) — ✅ complete 2026-12-21 by owner request: all tasks done and merged 2026-10-19 (`06078494`, `ccc15ae1`); project-lead sign-off in [OPTS-197](docs/planning/issues/tasks/OPTS-197-m0066-lead-signoff-and-size-limit-test.md) (not yet accepted)
  - [ ] Parked cars: no scrambled, missing or transparent meshes (R-01); BRT Citaro UV/mesh issues (R-09); flipped or misaligned building meshes (R-17); scrambled lantern posts (R-18); fixes with regression tests, remaining content defects registered.
- [ ] **🔬 UV Decoder Fleet Validation** — [M-0079](docs/src/roadmap/phase-10/M-0079.md) — ⏸ deferred by the project lead 2026-10-13
  - [ ] Decode every keyed `.o3d` of an installation, coverage report with the per-mesh table and the known-broken list, `opts-cli validate-uvs`, visual spot-checks, CI item. The heuristic decoder (P-1013 phases A–C) was retired 2026-10-16 (exact decoding, o3d.md Addendum 15), so this validation has no subject; candidate for retirement.
- [ ] **🧪 UV Decoder Texture Evidence** — [M-0104](docs/src/roadmap/phase-10/M-0104.md) — ⛔ obsolete since 2026-10-16 (exact decoding, o3d.md Addendum 14)
  - [ ] Feasibility first: does the plain texture atlas rank the true scrambler offset on the twin truth set; integrate into the smooth stage only on a go ([design](docs/src/architecture/uv-decoder-texture-evidence.md)).
- [x] **🚆 Train Formation Editor v1** — [M-0106](docs/src/roadmap/phase-10/M-0106.md) — ✅ done 2026-10-15 (`911fbad0`)
  - [x] `.zug` parser and presets, formation editor in the spawn menu, consist spawner with summed mass, TOML store ([design](docs/src/architecture/train-formation-editor.md)).
- [ ] **🌊 Water Rendering** — [M-0067](docs/src/roadmap/phase-10/M-0067.md) — 🟡 drawn since 2026-10-16, depth tint 2026-10-18; Q-M07 (marker rule, interpolation) and Q-M08 (water textures) open
  - [ ] Resolve the `.water` format semantics, parse the 1,485 corpus files, render water per tile without seams, reality-calibrated material (R-02).
- [x] **🚌 Session Vehicles** — [M-0068](docs/src/roadmap/phase-10/M-0068.md) (`f36b04c2`)
  - [x] Start with the map only; session vehicle registry; switch the active vehicle; despawn any session vehicle (R-03, R-04).
- [x] **💾 Session Save and Restore** — [M-0069](docs/src/roadmap/phase-10/M-0069.md) (`5fb809fd`)
  - [x] Versioned, section-based save format with a registry so weather, timetables and more can be added; Load game becomes real (R-05).
- [x] **🧰 Bus Configurations** — [M-0077](docs/src/roadmap/phase-10/M-0077.md) — 🟢 complete 2026-10-30 (`9189f044`)
  - [x] Named, quick-loadable configurations of bus, repaint and setvars (R-15).
- [x] **🎛️ Setvars** — [M-0078](docs/src/roadmap/phase-10/M-0078.md) (`34715ef9`)
  - [x] Per-bus setvar lists derived from `.cti`, varnamelists and the Add-on PDFs (facts only, ADR-0002), editor and apply (R-16).
- [x] **⚙️ Vehicle Dynamics** — [M-0073](docs/src/roadmap/phase-10/M-0073.md) (`5bc4a7cb`)
  - [x] World physics plus per-vehicle dynamics specs from vehicle data: mass, axle loads, per-wheel suspension, brake system; validated by measurable differences between vehicles (R-11).
- [ ] **🚌 BRT C2 Full Fix** — [M-0138](docs/src/roadmap/phase-10/M-0138.md) — requested 2026-10-20, ⏸ deferred the same day (first slice unmerged on `agent/c2-full-fix`)
  - [ ] Complete part census of `C2_2T.bus`, every part built, bound and drawn as authored or registered as a content defect; regression gate; the project lead's look.
- [ ] **🏙️ Content Fidelity Pass** — [M-0090](docs/src/roadmap/phase-10/M-0090.md) — 🟡 R-34/35/37–39/41 done or re-checked, R-36 partly, R-42 needs a position
  - [ ] Pedestrians, parked and driving cars (transparency, wheel animation), Hamburg partial loads, Wuppertal Schwebebahn stations and T-crossings (R-34 … R-42).
- [~] **🧑‍🤝‍🧑 Passenger & Routing System**
  - [x] Document the passenger simulation model in `docs/src/simulation/passengers.md` (written 2026-10-21 with M-0101) — prerequisite for M-0050's stop/boarding items (critical review 2026-10-11 F-023).
  - [~] Implement bus stop logic and passenger boarding/alighting — first slice [M-0101](docs/src/roadmap/phase-4/M-0101.md) 2026-10-21: `[busstop]` objects, boarding through the scripts' doors, tickets, articulated buses and trams; cash desk open; a free drive boarded nobody until 2026-11-22 (OPTS-036, [M-0152](docs/src/roadmap/phase-16/M-0152.md), done on `agent/free-drive`). *Requirement from rail operation (2026-10-12): a stop evaluates the leading head's direction of travel and door side, so a tram arriving B-head first is recognised without a mirrored second stop cube ([rail-vehicles §8–9](docs/src/simulation/rail-vehicles.md)).*
  - [~] Implement a basic routing algorithm (e.g., RAPTOR or Dijkstra via `petgraph`). *Vehicle routing over lanes exists (`LaneGraph::shortest_route`, used by scheduled AI and the route line on the map); passenger journey routing open.*

## 🔭 Phase 11: Advanced Systems, Realism & Continuous Improvement
*Goal: Build on the session-based simulator with the systems that make it feel finished: in-game map, comfort and accessibility settings, setvar and config depth, deeper and scheduled AI traffic, track switches, adaptive streaming, tunnels, real weather and its effect on driving, the OMSI event system, and a standing roadmap-review practice. Status: planned 2026-10-18; approved by the project lead 2026-10-20, open for implementation. Documents: [phase page](docs/src/roadmap/phase-11/README.md). Force feedback stays in [M-0102](docs/src/roadmap/phase-4/M-0102.md).*

- [~] **🧬 OMSI Event System Research and Consolidation** — [M-0118](docs/src/roadmap/phase-11/M-0118.md) — 🚧 in progress 2026-11-16: research and design drafted; census, base-engine classification, review and two acceptance items open. 2026-11-23: census script and base-engine table merged (`82b893b1`).
  - [~] Event taxonomy, dispatch, base event set, parameter formats, ordering, then a consolidation design (documents).
- [x] **🔁 Dev Agent Roadmap Review Process** — [M-0119](docs/src/roadmap/phase-11/M-0119.md) — ✅ closed 2026-12-21 on owner acceptance of the dry-run report (delivered `2c7a03ab`, dry run `35c4d275`)
  - [x] Prompt P-1010, CONTRIBUTING note, workflow reference and cadence (process).
- [x] **🧰 QoL Suite** — [M-0109](docs/src/roadmap/phase-11/M-0109.md) — ✅ done 2026-10-29: UI scale presets, font settings, door camera; smooth driver view measured (1.9 mm of 2 mm), no smoothing needed (`bf27bccd`)
  - [x] Door camera (done 2026-10-20).
  - [x] Smooth driver view (done 2026-10-29: measured, 1.9 mm of 2 mm, no smoothing needed).
  - [x] UI scale presets 100/125/150/200 %, UI font and base font size.
- [x] **🗺️ Full-Size In-Game Map and Map Switching** — [M-0108](docs/src/roadmap/phase-11/M-0108.md) — ✅ done 2026-10-19 (`c933a330`)
  - [x] Full-size map on F6 (pan, zoom, the whole map, position and heading); builds on the mini map (M-0071).
  - [x] Map switching from the Alt menu (builds on sessions M-0068/M-0069).
- [~] **🚇 Tunnel Detection and Spatial Zones** — [M-0115](docs/src/roadmap/phase-11/M-0115.md) — 🚧 in progress 2026-11-16, partial (zone model, tracker, per-tile registry wired to tile load and unload, sampler, `zones.query`, the debug overlay and the tile-loader feed of splines (OPTS-012, 2026-11-22) done; census, real-data check, detector prototypes and measurement open). 2026-11-23: the `sync_tile_zones` call-site test and the 15 m decision merged (`694239fd`). 2026-11-24: labelled set merged (`91e67c6a`); the 15 m rule fails the 95 % recall criterion; the threshold awaits an owner decision. 2026-11-24: threshold decided, keep 15 m; the 95 % recall criterion stays open.
  - [~] Tunnel detection and a `SpatialZone` abstraction as the precursor for reverb and light-room ambience.
- [x] **🎛️ Setvar Runtime Editor and CTI Value Types** — [M-0110](docs/src/roadmap/phase-11/M-0110.md) — ✅ done 2026-10-30 (`24d49bbb`)
  - [x] Alt-menu setvar editor (2026-10-20); ints, choices and numbers beyond binary exist since M-0078 and are carried by configurations; the per-option "needs respawn" marker and group headings are done 2026-10-30 (only documented restarts are marked; Q-SV02 stays open for the rest).
- [~] **🚦 AI Traffic Depth** — [M-0111](docs/src/roadmap/phase-11/M-0111.md) — 🟡 in progress since 2026-10-24 (audit, density-group routing, yellow by rowdiness, counters, parked obstacles)
  - [~] Audit, then obstacle braking, conservative lane change and traffic lights with `[rowdy_factor]` on top of M-0095/M-0049.
- [~] **🧭 Hybrid Tile and Object Streaming** — [M-0114](docs/src/roadmap/phase-11/M-0114.md) — 🟡 in progress 2026-11-16 (policy implemented; baselines, comparison runs and overlay pending)
  - [~] Streaming strategy that adapts to the player's speed: tiles at speed, objects when slow.
- [x] **🌦️ Real Weather Research** — [M-0116](docs/src/roadmap/phase-11/M-0116.md) — ✅ closed 2026-12-21 on owner acceptance (`d90d9897`); no-go for network weather (delegated decision 2026-12-13, accepted by the owner; feature not planned)
  - [x] Providers, licensing, offline policy, mapping to `.owt` presets, location source, go/no-go (research only). Delegated agent decision 2026-12-13: no-go accepted per `docs/src/architecture/real-weather.md` (`d90d9897`); the feature is not planned.
- [~] **🌧️ Weather Effects on Driving and Exhaust** — [M-0117](docs/src/roadmap/phase-11/M-0117.md) — 🚧 in progress 2026-11-16 (grip, AI, HUD hint and exhaust puffs with the setting and cap done; outlet from the vehicle data and on-screen checks open). 2026-11-23: `weather-2` merged (`28f16a6b`): the model's `[smoke]` emitter drives the exhaust outlet; a short block is a model warning (`fdb3508b`); `opts-wav` and `opts-debounce` split out. 2026-11-24: the trailer's own `[smoke]` emitter sets the outlet (`c09f37c0`), and the German `auspuff` names count as exhaust (`d43c1cf5`, OPTS-038); rail consists not covered. 2026-11-24: the trailer emitter fix is merged (`d43c1cf5`); rail consists remain open.
  - [~] Wet and snow grip, fog visibility hint, exhaust particles.
- [x] **🚏 Scheduled AI Traffic** — [M-0112](docs/src/roadmap/phase-11/M-0112.md) — ✅ done 2026-10-23 (`93ef14aa`)
  - [x] Buses, trams and trains that spawn at the route start, follow the timetable and despawn at the end (needs M-0099/M-0098).
- [x] **🛤️ Track Switch Interaction** — [M-0113](docs/src/roadmap/phase-11/M-0113.md) — ✅ done 2026-10-30 (`agent/m0113-click`): census, points state, HUD hint, `rail.switch`, tongue animation, scenario verification and the player's tongue click (`29898c3f`)
  - [x] Switch census from tiles, switch state, route announcement and lock rule for AI and player.

## 🎨 Phase 12: Visual Fidelity & Advanced Physics
*Goal: Close the visible gap between OPTS and a good OMSI 2 screenshot (dirt, light maps, wet and snowy surfaces, a modern lighting and anti-aliasing pipeline) and make vehicles behave under load (fuel or battery, passengers). Status: planned 2026-10-18; approved by the project lead 2026-10-20, open for implementation. Documents: [phase page](docs/src/roadmap/phase-12/README.md), [graphics design brief](docs/src/architecture/graphics-overhaul.md). Phase 8 keeps its own open items; M-0122 references them.*

- [~] **🧼 Material Overlays and Light Maps** — [M-0120](docs/src/roadmap/phase-12/M-0120.md) — 🚧 in progress (overlay core, setting and audit done; `[nightmapmode]`, `[matl_change]` and rendering checks open)
  - [ ] Audit, then render dirt, rain and condensation overlays from script variables; apply `[nightmapmode]` 0-4; overlay setting.
- [~] **🌧️ Wetness and Snow on Vehicles and Scenery** — [M-0121](docs/src/roadmap/phase-12/M-0121.md) — 🚧 in progress 2026-11-16: texture `.cfg` flags parsed, wetness ramp, material wetness, setting, snow and season variables, vehicle paint and tyres done; on-screen evidence open. 2026-11-23: on-screen snow cover from one game run merged (`b154c79d`); partly evidenced.
  - [~] Per-texture `[moisture]`/`[puddles]`, wet vehicles and scenery from the `Wetness` driver, `snow_visible` and winter variants.
- [~] **🧍 Passenger Load Physics** — [M-0124](docs/src/roadmap/phase-12/M-0124.md) — 🟡 reopened 2026-11-18 (OPTS-027): steer-axle steering effort built 2026-11-16; the dynamic-mass item below is open (acceleration and braking margins not evidenced, card note 2026-11-22); fore/aft load and the M-0073 rear-axle clause recorded as limits. 2026-11-23: the loaded-bus test merged on master (`637337f9`); the dynamic-mass item stays reopened. 2026-11-24: margin tests merged (`73d3b82a`, `b82387a8`); criteria 2 and 3 await owner decisions.
  - [ ] Dynamic mass from the passenger count into acceleration, braking, steering effort and ride height. *Status 2026-11-15 (owner decision):* the toggle exists (`gameplay.passenger_weight`, a bool, default on: `crates/opts-game/src/settings_registry/builtin/interface/gameplay.rs:137`, read in `crates/opts-game/src/passengers/weight.rs:13`), and the mass reaches acceleration and braking (`crates/opts-sim/src/vehicle/step.rs:145`, `crates/opts-sim/src/vehicle/consist_ops.rs:77`). **Not built:** the steer-axle load input for the load-dependent steering effort. The handling part is built on 2026-11-16 (`agent/m0124`): `steering_authority` in `crates/opts-sim/src/vehicle/step.rs` scales the yaw response by the unladen mass over the mass with passengers (1 with no load). Before that, the steering code had no mass term (checked by reading, 2026-11-15).
- [~] **⛽ Fuel and Battery State** — [M-0123](docs/src/roadmap/phase-12/M-0123.md) — 🚧 in progress 2026-11-16 (fourth pass: bar gauge `fuel-bar`, `tank_percent` fed to the scripts, refuel key F12): simulation core, setting, save section, control command and HUD readout (`fuel`, `fuel-low`, text only) done; bar gauge, `tank_percent` and refuel key F12 built; on-screen checks, script authority, refuel-when-stopped and audit open. 2026-11-23: `fuel-battery-2` merged (`dd8349ca`): refuel refused above 0.5 m/s; removal check not yet run. 2026-11-24: removal check of the speed guard on master (`f246e59e`); refusal feedback open on an unmerged branch. 2026-11-24: refusal feedback merged (`438d4d2c`): toast on F12 and `refused` in `vehicle.fuel`; on-screen check open.
  - [~] Fuel/battery depletion, torque cut at empty, `tank_percent` to scripts, HUD gauge, Off/Realistic/Accelerated, session save.
- [ ] **🪟 Glass Ignores Ambient Occlusion** — [M-0175](docs/src/roadmap/phase-12/M-0175.md) — 🚧 in progress 2026-12-04: glass shades with its own normal (`a9a5f0f9`, OPTS-136). Scope for the player's bus accepted by delegated agent decision 2026-12-13 (not an owner decision); traffic, trains and scenery moved to M-0176. Remaining sign-off: the project lead's visual look at the before and after images (criterion 4) and the OPTS-135 check; the line stays unticked until then. Blocks the AO deliverable of M-0122.
- [ ] **🪟 Glass Shades With Its Own Normal on All Vehicles and Scenery** — [M-0176](docs/src/roadmap/phase-12/M-0176.md) — 📝 proposed 2026-12-04: the glass copy with the pane's own normal on AI traffic, trains and scenery.
- [~] **✨ Graphics Overhaul** — [M-0122](docs/src/roadmap/phase-12/M-0122.md) — 🚧 in progress 2026-11-16: bloom done; PBR, AO, AA, measurements and ladder placement open. 2026-11-23: `graphics-2` merged (`99412aba`): position tag in `opts-position-tag`, staged bloom test. 2026-11-24: frame times measured on a loaded machine: the 16.7 ms criterion is not met at any bloom setting; rerun on an idle machine open. 2026-11-24: loaded measurement merged (`84f608d4`): the criterion is not met at any setting; idle rerun open.
  - [~] PBR audit, ambient occlusion, anti-aliasing decision, restrained bloom; benchmarked on an RTX 3060 at 1080p against the reference ([design brief](docs/src/architecture/graphics-overhaul.md)).

---

## 🏗️ Phase 13: Crate Architecture: Legacy vs. Native Separation
*Goal: a strict boundary between legacy OMSI data (`opts-omsi`, a leaf adapter) and native OPTS data (`opts-model`, TOML), with shared types in a base crate so there is no circular dependency; `opts-bevy`, `opts-sim` and `opts-game` never depend on `opts-omsi`. Status: delivered 2026-10-19 (the migration of the consumers to the native model is the follow-up; not started as of 2026-10-25, no milestone yet). Documents: [phase page](docs/src/roadmap/phase-13/README.md).*

- [x] **🔎 Data-Model Separation: Audit, Options and ADR-0014** — [M-0131](docs/src/roadmap/phase-13/M-0131.md) — ✅ done 2026-10-19 (`1e155242`)
  - [x] Audit of `opts-core` (math, parsers, OMSI data, domain model), three crate-graph options with a recommendation, dependency lists, importer location; checkpoint 1.
- [x] **🏗️ New Crates and Shared Types** — [M-0132](docs/src/roadmap/phase-13/M-0132.md) — ✅ done 2026-10-19 (`1e155242`)
  - [x] Scaffolding, workspace members, shared domain types moved with `git mv`, `opts-core` re-exports.
- [x] **📦 Move the OMSI Parsers into `opts-omsi`** — [M-0133](docs/src/roadmap/phase-13/M-0133.md) — ✅ done 2026-10-19 (file: `9d8771ad`)
  - [x] Format modules moved, corpus tests identical, no engine crate depends on `opts-omsi`.
- [x] **📚 Native Model, Importer, Workspace Wiring and Documentation** — [M-0134](docs/src/roadmap/phase-13/M-0134.md) — ✅ done 2026-10-19 (`1e155242`)
  - [x] `opts-model` stubs, importer, workspace updated, ADR-0014 accepted, crate graph and CONTRIBUTING updated, merge `--no-ff`.
- [ ] **🧭 Migrate `opts-bevy` off the `opts-core` OMSI facade** — [M-0177](docs/src/roadmap/phase-13/M-0177.md) — 🟡 in progress 2026-12-07: S0 to S4, S6, S8, S9, S10, S11, S13 and S14 done, S7 done except S7c2a and S7c2d (owner decision), S9e partly done (abs height on the record; the sco loader is S9e2), S12 records done with consumers open, S15 and S17 done, S16 and S18 open; ratchet opts-bevy 48 (was 113)
  - [ ] Replace `opts_core` OMSI imports in `opts-bevy` with `opts-omsi` or `opts-model` paths; ratchet in `docs/dev/omsi-uses-known.txt` falls as uses go.
- [x] **🧭 Migrate `opts-sim` off the `opts-core` OMSI facade** — [M-0178](docs/src/roadmap/phase-13/M-0178.md) — ✅ closed 2026-12-06 (issue #6): 0 uses (was 25); S0 to S6 done, S6 in `d287e849`
  - [ ] Replace `opts_core` OMSI imports in `opts-sim`; lower the ratchet from 31.
- [x] **🧭 Migrate `opts-traffic` and `opts-traffic-lanes` off the `opts-core` OMSI facade** — [M-0179](docs/src/roadmap/phase-13/M-0179.md) — ✅ done 2026-12-05 (issue #6): S1 (`94e1daea`), S2 (`95b0ad25`) and S3 (`33392c2d`) done; opts-traffic 0 uses, opts-traffic-lanes 0
  - [x] Replace `opts_core` OMSI imports in both crates; ratchet lowered to 0 and 0.
- [x] **✅ Migrate `opts-catalogue` off the `opts-core` OMSI facade** — [M-0180](docs/src/roadmap/phase-13/M-0180.md) — ✅ Done (decision 0056, option B, medium): S1 native records and ADR done (4a291bbf); S2 importer scan functions done (be1b9f41); S3 scenery and spline read importer records (e396d56a); S4 maps read the importer record (3ca0f824); S5 vehicles read the importer record with first-block raw fields (e62843c5); S6 path helpers done (1f5bf4f0); S7 done (3f45b1db: `friendly_name` through `opts-importer`, `opts-core` removed from the catalogue, ratchet 0)
  - [ ] Replace `opts_core` OMSI imports in `opts-catalogue`; the smallest consumer, a trial of the pattern.

---

## 🛠️ Phase 14: Vehicle Overrides & Visual Editor
*Goal: customise vehicles without touching the OMSI installation: swap sound, script and constant sets between vehicles and edit meshes in the game, through a `VehicleProfile` TOML patch layer with compatibility validation. Status: proposed 2026-10-19 by the project lead; design first, a checkpoint before implementation. Documents: [phase page](docs/src/roadmap/phase-14/README.md).*

- [ ] **📐 Vehicle Profile Design: Override Schema, Validation and Editor Architecture** — [M-0135](docs/src/roadmap/phase-14/M-0135.md) — 📝 proposed 2026-10-19
  - [ ] `vehicle-profiles.md` and `vehicle_override.md`: schema, load sequence, validation of scripts, sounds and meshes, editor architecture; checkpoint.
- [ ] **🧩 Vehicle Profile Schema, Loader and Validation** — [M-0136](docs/src/roadmap/phase-14/M-0136.md) — 📝 proposed 2026-10-19
  - [ ] TOML profiles in `~/.local/share/opts/vehicles/`, sound/script/constant/mesh overrides, validation warnings, derived vehicles in the selection.
- [ ] **🛠️ In-Game Visual Mesh Editor** — [M-0137](docs/src/roadmap/phase-14/M-0137.md) — 📝 proposed 2026-10-19
- [ ] **🏗️ Editor Builder Tool and Asset Library** — [M-0181](docs/src/roadmap/phase-14/M-0181.md) — 📝 proposed 2026-12-08 (OPTS-145); blocked by [M-0051](docs/src/roadmap/phase-6/M-0051.md)
  - [ ] Picking, gizmos, catalogue browser, live swap, undo, saving profiles.

---

## 🤖 Phase 15: AI-Optimized Code Structure & Pre-Commit Enforcement
*Goal: minimise AI-agent input and output token consumption across the workspace by enforcing a 150-line source file rule (150 lines of code per `.rs` file, owner decision 2026-11-15; the 2026-10-28 proposal had a 250-line inline-test trigger and a 350-line ceiling, now superseded), an 80-line function ratchet, and Bevy `SystemParam` bundling—backed by fast `< 1.5 s` pre-commit and CI gates. Status: proposed 2026-10-28; in progress. Documents: [phase page](docs/src/roadmap/phase-15/README.md), [AI-Agent Token Optimization](docs/src/architecture/ai-token-optimization.md), [Coding Standards §3.14](docs/src/contributing/standards.md).*

- [x] **🛡️ Structure Audit v2 & Pre-Commit Ratchet Gates** — [M-0147](docs/src/roadmap/phase-15/M-0147.md) — ✅ done 2026-10-28 (`1e376e19`)
  - [x] Lower `FILE_LIMIT` to 350 code lines, flag production files > 250 code lines with inline `#[cfg(test)]`, ratchet functions > 80 lines (`docs/dev/function-known.txt`) and `too_many_arguments`/`type_complexity` allows, and run `structure_audit.py check` + `omsi_uses.py --check` in `scripts/pre-commit` and `.github/workflows/ci.yml`.
- [x] **🧪 Batch 1: Inline Test Extraction Above 250 Lines** — [M-0148](docs/src/roadmap/phase-15/M-0148.md) — ✅ done 2026-10-28 (`a8f95b6e`)
  - [x] Move inline `#[cfg(test)] mod tests` blocks out of the 101 production files > 250 code lines into sibling `tests.rs` files (removing 9,274 test lines from production context, dropping `docs/dev/structure-known.txt` from 210 to 121 entries, and keeping all 2,630 `#[test]` attributes).
- [x] **✂️ Batch 2: Production File Splits to the 350-Line Ceiling** — [M-0149](docs/src/roadmap/phase-15/M-0149.md) — ✅ done 2026-10-28 (`606e50ef`)
  - [x] Split the 102 remaining production files > 350 non-test code lines (and 18 oversized test/example files) along concern boundaries into 150–220 line modules.
- [x] **🧩 Batch 3: Function Size Ratchet (< 80 Lines) & ECS `SystemParam` Bundling** — [M-0150](docs/src/roadmap/phase-15/M-0150.md) — ✅ done 2026-10-30: `function-known.txt` empty, 0 functions over 80 lines, 0 signature allows. (`0d2ecf87`)
  - [x] Decompose the production functions > 80 code lines into helpers and replace the `too_many_arguments`/`type_complexity` allows with `#[derive(SystemParam)]` structs: done 2026-10-30 (M-0150); `python3 scripts/structure_audit.py check` on 2026-11-15 reports 0 functions > 80 LOC and 0 signature allows.
- [x] **📏 Batch 4: Source Files to the 150-Line Rule** — [M-0151](docs/src/roadmap/phase-15/M-0151.md) — 🟢 Complete (2026-11-16): all files under the 150-line limit; acceptance 3 (`//!` module doc, enforced by `structure_audit.py`) and G1 (`./scripts/local-ci.sh` passes on the final tree) met (`8e5faa67`)
  - [x] Split the source files over 150 code lines by concern, one batch per crate, largest first (2026-11-15 baseline: 536 of 2,153 `crates/**/*.rs` files over the limit, 736 at the owner decision). Checked 2026-11-16: `docs/dev/structure-known.txt` is empty and `python3 scripts/structure_audit.py check` reports 0 files over 150 LOC; the milestone lists the criteria still open. Closed 2026-12-13 (`17d8a78b`): the split is complete under the standard (audit: 0 files over 150 code lines, 0 functions over 80; no file needed splitting). Still open under M-0151: acceptance 4, `./scripts/local-ci.sh` on the final tree, not yet run.

---

## 🚌 Phase 16: Feature parity with OMSI: bus operation
*Goal: close the OMSI 2 bus-operation gaps in the order of player impact (boarding, failures, cash, timetable circuits, stops, stop sequence, voices, depot service). Status: proposed 2026-11-18 from the [OMSI parity matrix](docs/audit/omsi-parity-matrix-2026-11-18.md); since 2026-11-22 every milestone of this phase has code on `master` (M-0155 done, the other seven in progress). Documents: [phase page](docs/src/roadmap/phase-16/README.md).*

- [~] **🎫 Free-drive boarding rule** — [M-0152](docs/src/roadmap/phase-16/M-0152.md) — rule decided 2026-11-22; done 2026-11-22 on `agent/free-drive` (rule) and `agent/free-drive-rig` (boarding-path tests); in-game check open. (GAP-01, OPTS-036)
  - [x] Rule: a free drive boards anyone whose destination the stop serves; implemented, with an `admits` test for a bus with no timetable run.
- [~] **🔧 Breakdowns, failures and repair** — [M-0157](docs/src/roadmap/phase-16/M-0157.md) — owner decided 2026-11-30 that breakdowns are wanted (setting default Off); first slice: electrics, with a repair control (GAP-03). In progress on `agent/m0157-breakdowns`.
  - [ ] Decision memo; if approved, one failure class with repair, off by default.
- [~] **💶 Cash desk and change** — [M-0156](docs/src/roadmap/phase-16/M-0156.md) (GAP-06): sales, change and `givechangecoin` built with an OPTS rule (decision 0028); the Help keys, the printer and the in-game check are open
  - [ ] Money model, change action, `GivenTicket` and `GiveChangeCoin` acting on it.
- [x] **📅 Timetable circuits by day type and night** — [M-0155](docs/src/roadmap/phase-16/M-0155.md) (GAP-07) — done 2026-12-01 in `4cd96cd1` on `agent/m0155-circuits`.
  - [x] Circuit selection from `TTData` by day type and time; night lines only at night (scheduled traffic, `4cd96cd1`). Open: holidays, chrono dates, passenger weights, and the in-game check of a night line.
- [~] **🛑 Stop request and stop-door interlocks** — [M-0153](docs/src/roadmap/phase-16/M-0153.md) (GAP-08)
  - [~] Stop request light and button: done in `7b945eb4` (2026-12-01), the request is latched from riders with one stop to go and met at the stop; the in-game lamp check is open.
  - [~] Rear button `door_haltewunsch_2` (`892097cc`): the rear rider's request reaches exit 2 and 3 and the script's rear lamp (test in `opts-sim-passengers`, `door-3.osc:319-320`); the in-game lamp is open.
  - [~] Rear-door and baby-switch interlocks: the host holds back door openers above 3 km/h and not the rear button or the baby switch (test in `opts-bevy`). The script interlocks (`door-3.osc:73-76, 104-106, 407-413`) are open for a game check; no host test.
- [~] **🗺️ Alighting on the real stop sequence** — [M-0154](docs/src/roadmap/phase-16/M-0154.md) (GAP-14)
  - [~] Passengers on a timetable run alight at a later stop of the run, coupled to the run's stop index (`bus.set_stop`); free drives keep the ride length. Three-stop tests in `opts-sim-passengers`. Slice in `b7944581` on `agent/m0154-alighting`; in-game check open.
- [x] **🔊 Passenger greetings and voices** — [M-0159](docs/src/roadmap/phase-16/M-0159.md) (GAP-16) — closed 2026-12-21 by owner request; first slice `f65b84f1`; game-run check moved to [OPTS-196](docs/planning/issues/tasks/OPTS-196-m0159-greeting-game-run-and-spatial-playback.md)
  - [ ] Greeting on boarding, voice per ticket pack, through the audio system.
- [~] **🧽 Depot wash and tanking** — [M-0158](docs/src/roadmap/phase-16/M-0158.md) (GAP-19) — in progress on `agent/m0158-depot-places`: the depot wash and timed tanking model; `[depot]` placed objects give depot places, but the corpus check is mixed (5 of 10 sampled are depot-like, 3 are not), so no in-game caller yet.
  - [ ] Wash in a depot zone (`veh_wash`); tanking takes a modelled time at a depot or station.

---

## 🏙️ Phase 17: Feature parity: world, traffic and vehicle systems
*Goal: close the remaining OMSI 2 parity gaps in the world, traffic, rail and vehicle systems. Status: proposed 2026-11-18 from the [OMSI parity matrix](docs/audit/omsi-parity-matrix-2026-11-18.md); the articulation, tunnel, traffic, pedestrian and snow items are owned by milestones already in progress and are listed here in gap order. Documents: [phase page](docs/src/roadmap/phase-17/README.md).*

- [ ] **🧩 Articulation seam (GAP-02)** — [M-0053](docs/src/roadmap/phase-4/M-0053.md), in progress (existing)
  - [ ] Multi-angle, multi-trailer live seam test with a pivot-at-H assertion; pitch and roll (OPTS-075; no issue file exists for the old OPTS-011 and OPTS-037 references).
- [~] **🚇 Tunnel zones fed by the tile loader (GAP-04)** — [M-0115](docs/src/roadmap/phase-11/M-0115.md), feed done 2026-11-22 and call-site test 2026-11-23 (OPTS-012); thresholds, labelled maps and the overlay check stay open on M-0115
  - [ ] Feed the parsed splines; label one real tunnel (OPTS-012).
- [x] **🔌 Battery-off path test (GAP-05)** — [M-0160](docs/src/roadmap/phase-17/M-0160.md) (OPTS-014; closed 2026-12-30: `9e29cfb9`, `4821afee`, decision 0073)
  - [ ] Script-rig test of the battery switch; the four HH109 `cockpit.osc` files checked and recorded.
- [ ] **🚋 Rail control scheme (GAP-09)** — [M-0161](docs/src/roadmap/phase-17/M-0161.md)
  - [ ] Lever and direction for the trams, mapped to their script variables, documented and in Help.
- [ ] **⚡ Overhead line and pantograph (GAP-10)** — [M-0162](docs/src/roadmap/phase-17/M-0162.md)
  - [ ] Research note and design first; then a pantograph state and a power input.
- [ ] **🚦 Bus-priority signals and AI reaction to the player (GAP-11, GAP-13)** — [M-0111](docs/src/roadmap/phase-11/M-0111.md), in progress (existing)
  - [ ] Bus-priority behaviour at signals; AI traffic reacts to the player (collisions.md item 1).
- [ ] **🚶 Pedestrian crossings and signals (GAP-12)** — [M-0050](docs/src/roadmap/phase-4/M-0050.md), in progress (existing)
  - [ ] Yield at crossings, using the M-0111 signal model.
- [ ] **❄️ Snow and wetness load order (GAP-15)** — [M-0121](docs/src/roadmap/phase-12/M-0121.md), in progress (existing)
  - [ ] Refresh loaded textures on a snow-flag change, or record the limit (OPTS-016).
- [ ] **🌡️ Cabin climate (GAP-17)** — [M-0163](docs/src/roadmap/phase-17/M-0163.md)
  - [ ] Heater state reaches `Cabinair_Temp`; confirmed on screen.
- [~] **⌨️ Help table complete (GAP-18)** — [M-0164](docs/src/roadmap/phase-17/M-0164.md) (OPTS-015)
  - [ ] Missing rows added; reverse test over every bound action.

---

## 🧪 Phase 18: Feature research backlog (proposed 2026-11-22)
*Goal: record the owner's decisions on the OMSI 2 and LOTUS Simulator feature research, and open a proposed milestone for each item the owner placed in scope. Status: proposed 2026-11-22 from the [feature research report](docs/audit/feature-research-omsi-lotus-2026-11-22.md); only M-0170 is started (2026-12-02), nothing else here is approved to start. Documents: [phase page](docs/src/roadmap/phase-18/README.md).*

- [ ] **🛞 ABS and ASR driver aids (RG-02)** — [M-0165](docs/src/roadmap/phase-18/M-0165.md) (OPTS-043), proposed
- [ ] **🎯 TrackIR head tracking (RG-04)** — [M-0166](docs/src/roadmap/phase-18/M-0166.md) (OPTS-045), proposed
- [ ] **🏆 Career and progression (RG-06)** — [M-0167](docs/src/roadmap/phase-18/M-0167.md) (OPTS-047), proposed; owner confirmation of scope to come
- [ ] **🕹️ Driver's desk hardware interface (RG-08)** — [M-0168](docs/src/roadmap/phase-18/M-0168.md) (OPTS-049), proposed; gamepad and wheel stay in [M-0035](docs/src/roadmap/phase-7/M-0035.md)
- [ ] **🔁 Vehicle component swaps (RG-11)** — [M-0169](docs/src/roadmap/phase-18/M-0169.md) (OPTS-052), approved 2026-11-25, not started; separate from M-0135
- [~] **🎫 Stop-dependent fares (RG-12)** — [M-0170](docs/src/roadmap/phase-18/M-0170.md) (OPTS-053), in progress: stops only, zone fares not built (decision 0035)
- [ ] **💥 Collision response: passengers, police and ambulance (RG-03)** — [M-0171](docs/src/roadmap/phase-18/M-0171.md) (OPTS-044), proposed
- [ ] **🧭 Scenario editor: scenarios, challenges and scoring (RG-07)** — [M-0172](docs/src/roadmap/phase-18/M-0172.md) (OPTS-048), proposed
- [ ] **🚓 Roaming emergency and service vehicles (global.cfg)** — [M-0173](docs/src/roadmap/phase-18/M-0173.md) (OPTS-054, owner request), proposed
- [ ] **📐 UI alignment and spacing consistency, Help and Settings (QoL)** — [M-0174](docs/src/roadmap/phase-18/M-0174.md) (OPTS-055, owner report 2026-11-22), proposed; placed here until the owner names a phase

---

## 🧱 Phase 19: Template Alignment (standard crates)
*Goal: align OPTS to the template project in `local/agentic-starter-for-rust-main`: `opts-cli`, `opts-logging` and `opts-debugging` as the three standard crates, with the template's acceptance rules. Status: proposed 2026-12-09 by the project lead; three owner decisions (D1 to D3 in OPTS-152) come first.*

- [ ] **🧱 Standard Crates: cli, logging, debugging** — [M-0182](docs/src/roadmap/phase-19/M-0182.md) — 📝 proposed 2026-12-09 ([OPTS-152](docs/planning/issues/epics/OPTS-152-epic-align-opts-to-template-project.md))
  - Decided D1 to D3 (2026-12-09: extend `opts-cli`, extend `opts-logging`, keep `opts-debugger` and create `opts-debugging`).
  - [x] Decision D4: the dependency record in `docs/decisions/` (`de5532bd`, [decision 0058](docs/decisions/0058-iss152-d4-standard-crate-dependencies.md)).
  - [ ] `opts-logging`: levels, structured events, sinks, scopes, spans, bounded queue, redaction, configuration precedence.
  - [ ] `opts-debugging`: crash reports, invariants, timing, introspection, health checks, feature-gated helpers.
  - [ ] `opts-cli`: command groups `app`, `debug`, `log`, `config`, `version`; `--dry-run`, `--format json`, exit codes, completions.
  - [ ] Tracked as [OPTS-192](docs/planning/issues/stories/OPTS-192-opts-cli-command-groups.md): the missing groups, `--dry-run` and generated completions.

---

## ⚡ Phase 20: Performance and machine utilisation
*Goal: turn the performance paradigm audit (`docs/dev/audits/perf-paradigms-2026-12-11.md`) into measured work: trustworthy measurements first, then the traffic tick, tile spawn budget, mirror cost, coordinator and the measured work that follows. Status: proposed 2026-12-11; M-0185 done, M-0183, M-0184 and M-0188 in progress, the rest not started; all ten owner questions decided 2026-12-11 (OPTS-180 to OPTS-189).*

- [x] **⚡ Measurement trustworthiness** — [M-0183](docs/src/roadmap/phase-20/M-0183.md) — ✅ Complete (2026-12-21): protocol page and gate script `b87f3e20`, benches `4b915de1`, load-before-only rule `b02e930d`, frame runs `b0bd24dc` ([OPTS-155](docs/planning/issues/gaps/OPTS-155-perf-measurement-trustworthy.md))
- [~] **⚡ Determinism rules** — [M-0184](docs/src/roadmap/phase-20/M-0184.md) — 🟡 in progress 2026-12-12: rules page and baseline test written; ADR 0070 accepted 2026-12-13; ADR 0071 replay format proposed on master, review in progress; replay format open ([OPTS-188](docs/planning/issues/tasks/OPTS-188-perf-q9-determinism-page.md), [OPTS-191](docs/planning/issues/tasks/OPTS-191-perf-replay-format.md))
- [x] **⚡ Traffic tick data structures** — [M-0185](docs/src/roadmap/phase-20/M-0185.md) — ✅ closed 2026-12-13 at `5cddc00a`: four behaviour-preserving slices and a phantom-scan block skip on master; golden hashes unchanged; valid steady-state bench shows about 9× lower p50 at 1k, 5k and 10k agents (earlier 'no gain' result superseded). N2 research spike moved to OPTS-190. [OPTS-190](docs/planning/issues/tasks/OPTS-190-perf-n2-snapshot-commit-spike.md)
- [ ] **⚡ Tile spawn budget** — [M-0186](docs/src/roadmap/phase-20/M-0186.md) — 🟡 in progress: entity cap per streaming frame; measurement open ([OPTS-157](docs/planning/issues/tasks/OPTS-157-perf-tile-spawn-spikes.md))
- [ ] **⚡ Mirror-camera cost** — [M-0187](docs/src/roadmap/phase-20/M-0187.md) — 🚧 in progress: refresh cadence in code, measurement open ([OPTS-158](docs/planning/issues/tasks/OPTS-158-perf-mirror-cost.md))
- [~] **⚡ Tile coordinator and load path** — [M-0188](docs/src/roadmap/phase-20/M-0188.md) — 🟡 in progress 2026-12-25: indexed coordinator lookup; in-flight limit, load timings and N5 open ([OPTS-160](docs/planning/issues/tasks/OPTS-160-perf-tile-coordinator-quadratic.md))
- [~] **⚡ Static merging and instancing** — [M-0189](docs/src/roadmap/phase-20/M-0189.md) — 🟡 in progress: setting in (OPTS-183), game check open ([OPTS-159](docs/planning/issues/tasks/OPTS-159-perf-static-merging.md))
- [ ] **⚡ Ground composition off the frame thread** — [M-0190](docs/src/roadmap/phase-20/M-0190.md) — 📝 proposed 2026-12-11 ([OPTS-161](docs/planning/issues/tasks/OPTS-161-perf-ground-compose-frame-thread.md))
- [~] **⚡ Allocation and scratch buffers** — [M-0191](docs/src/roadmap/phase-20/M-0191.md) — 🚧 in progress: allocation counts per step recorded; fix not started ([OPTS-162](docs/planning/issues/tasks/OPTS-162-perf-allocation-per-step.md))
- [ ] **⚡ Zero-copy read path** — [M-0192](docs/src/roadmap/phase-20/M-0192.md) — 📝 proposed 2026-12-11 ([OPTS-163](docs/planning/issues/tasks/OPTS-163-perf-zero-copy-omsi-read.md))
- [ ] **⚡ Content-addressed derived-data store** — [M-0193](docs/src/roadmap/phase-20/M-0193.md) — 📝 proposed 2026-12-11 ([OPTS-164](docs/planning/issues/tasks/OPTS-164-perf-content-addressed-derived-data.md))
- [ ] **⚡ Script-tape compilation (research)** — [M-0194](docs/src/roadmap/phase-20/M-0194.md) — 📝 proposed 2026-12-11 ([OPTS-167](docs/planning/issues/tasks/OPTS-167-perf-n3-script-tape.md))
- [ ] **⚡ Arc-length lane tables (research)** — [M-0195](docs/src/roadmap/phase-20/M-0195.md) — 📝 proposed 2026-12-11 ([OPTS-172](docs/planning/issues/tasks/OPTS-172-perf-n8-arc-length-tables.md))
- [ ] **⚡ New crate C1: opts-spatial-lanes** — [M-0196](docs/src/roadmap/phase-20/M-0196.md) — 📝 proposed 2026-12-11 ([OPTS-174](docs/planning/issues/tasks/OPTS-174-perf-c1-opts-spatial-lanes.md))
- [ ] **⚡ New crate C2: opts-omsi-view** — [M-0197](docs/src/roadmap/phase-20/M-0197.md) — 📝 proposed 2026-12-11 ([OPTS-175](docs/planning/issues/tasks/OPTS-175-perf-c2-opts-omsi-view.md))
- [ ] **⚡ New crate C3: opts-derived** — [M-0198](docs/src/roadmap/phase-20/M-0198.md) — 📝 proposed 2026-12-11 ([OPTS-176](docs/planning/issues/tasks/OPTS-176-perf-c3-opts-derived.md))
- [ ] **⚡ New crate C4: opts-frame-ledger** — [M-0199](docs/src/roadmap/phase-20/M-0199.md) — 📝 proposed 2026-12-11 ([OPTS-177](docs/planning/issues/tasks/OPTS-177-perf-c4-opts-frame-ledger.md))
- [ ] **⚡ New crate C5: opts-simd-math** — [M-0200](docs/src/roadmap/phase-20/M-0200.md) — 📝 proposed 2026-12-11 ([OPTS-178](docs/planning/issues/tasks/OPTS-178-perf-c5-opts-simd-math.md))
  - C6 (`opts-gpu-cull`) is deferred: [OPTS-179](docs/planning/issues/tasks/OPTS-179-perf-c6-opts-gpu-cull-deferred.md).
  - ADRs to be written when their milestone starts: 0065 to 0069 (new crates), 0070 (determinism), 0071 (`unsafe`); see the phase page.

---

## 🧰 Phase 21: Content authoring tooling
*Goal: let an AI agent create OPTS content (scenery objects, vehicles, interiors) in Blender, with the project documentation as its SDK and the local CI as the check. Status: proposed 2026-12-25; research and strategy written, implementation not started.*

- [ ] **🧰 Blender agent toolkit: research and strategy** — [M-0201](docs/src/roadmap/phase-21/M-0201.md) — 📝 proposed 2026-12-25 ([OPTS-200](docs/planning/issues/epics/OPTS-200-blender-agent-toolkit-epic.md)); reports in [docs/dev/research/blender-toolkit/](docs/dev/research/blender-toolkit/)
- [ ] **🚌 Vehicles and complex objects from pictures** — [M-0210](docs/src/roadmap/phase-21/M-0210.md) — 📝 proposed 2026-12-31: an agent rebuilds real vehicles from pictures and a modular system of parts; planning only

## 🧩 Phase 22: OPTS scripting language and built-in editor
*Goal: an OPTS scripting language, easy to learn and use, for scripts on vehicles, people and objects and for extending the core application, with a built-in IDE-like editor. Status: proposed 2026-12-25; research and strategy written, implementation not started.*

- [ ] **🧩 Scripting language: research and strategy** — [M-0202](docs/src/roadmap/phase-22/M-0202.md) — 📝 proposed 2026-12-25 ([OPTS-215](docs/planning/issues/epics/OPTS-215-epic-opts-scripting-language-and-built-in-editor.md)); reports in [docs/dev/research/opts-scripting/](docs/dev/research/opts-scripting/)

## 🔌 Phase 23: VBL Compatibility
*Goal: make OPTS natively compatible with the Vehicle Behaviour Language (VBL, `.vbl`) as a high-level declarative front-end compiling to `opts-script-lang`, with full unit parity, diagnostic mapping for `opts-script-canvas`, portal low-pass acoustics, and vehicle-local spatial zones. Status: complete 2026-12-29 (`24ddf7c1c`; [research summary](docs/dev/research/vbl-compatibility-2026-12-29.md)).*

- [x] **📏 VBL unit parity in `opts-script-lang`** — [M-0203](docs/src/roadmap/phase-23/M-0203.md) — 🟢 complete 2026-12-29 (`24ddf7c1c`)
- [x] **🩺 VBL diagnostics & `opts-script-canvas` interop** — [M-0204](docs/src/roadmap/phase-23/M-0204.md) — 🟢 complete 2026-12-29 (`24ddf7c1c`)
- [x] **🔊 Portal low-pass acoustics & room isolation (`opts-audio-curves`)** — [M-0205](docs/src/roadmap/phase-23/M-0205.md) — 🟢 complete 2026-12-29 (`24ddf7c1c`)
- [x] **🗺️ Vehicle-local spatial zones (`opts-spatial-zones`)** — [M-0206](docs/src/roadmap/phase-23/M-0206.md) — 🟢 complete 2026-12-29 (`24ddf7c1c`)
- [ ] **📦 Native content pack & VBL scripting strategy** — [M-0207](docs/src/roadmap/phase-23/M-0207.md) — 🟡 decisions `D-P23-1`–`D-P23-4` answered 2026-12-29 (TOML canonical, `.vbl` day one via pure-Rust `opts-vbl`, `assets/packs/` gitignored, native DSP eval; [strategy](docs/dev/research/native-packs-and-vbl-strategy-2026-12-29.md))
- [~] **🧬 Anima, the OPTS content language (design)** — [M-0208](docs/src/roadmap/phase-23/M-0208.md) — 🚧 in progress, ADR accepted 2026-12-31, specification parts 1 to 4 drafted ([ADR-0061](docs/src/adr/0061-anima-language.md))
- [~] **🧬 Anima front end: parser and type checker** — [M-0209](docs/src/roadmap/phase-23/M-0209.md) — 🚧 in progress since 2026-12-31, lexer first

## ♾️ Phase 999: Refactoring Taskforce (continuous)
*Goal: keep the code navigable by running a structural cleanup (no behaviour change) at the end of every development cycle, before each versioned public release; the phase never closes. Baseline 2026-10-19: 846 `.rs` files, 87 over 500 total lines, 19 over 1,000 ([Phase 999 README](docs/src/roadmap/phase-999/README.md)).*

- [x] **📏 Structure Audit Tool and Baseline** — [M-0125](docs/src/roadmap/phase-999/M-0125.md) — ✅ done 2026-10-19 (`9fde9d2c`)
  - [x] `scripts/structure_audit.py` (files, functions, modules, crates, standards, tests), the baseline report and a ratchet checked by `local-ci.sh`.
- [x] **🔁 Refactoring Cycle Protocol and Release Gate** — [M-0126](docs/src/roadmap/phase-999/M-0126.md) — ✅ done 2026-10-19 (`dfb31b20`)
  - [x] Cycle template, process prompt P-1015, release-gate checklist in the release process, a dry run.
- [x] **✂️ Cycle 1, Batches 1 and 2: Low- and Medium-Risk Splits** — [M-0127](docs/src/roadmap/phase-999/M-0127.md) — ✅ done 2026-10-19 (`8695a409`)
  - [x] Plan, then split the clean and the somewhat tangled oversized files along concerns, API paths kept.
- [x] **🧱 Cycle 1, Batches 3 and 4: High-Risk Splits and Structural Cleanup** — [M-0128](docs/src/roadmap/phase-999/M-0128.md) — ✅ done 2026-10-19 (`b5ce877d`)
  - [x] The hot and widely used files, misplaced files, oversized test files.
- [x] **🧩 Cycle 1, Batch 5: Crate-Level Decisions** — [M-0129](docs/src/roadmap/phase-999/M-0129.md) — ✅ done 2026-10-19 (`e1e3a682`)
  - [x] An ADR per crate merge, split or rename; default keep; execute only what is approved.

---

## 🧹 Deferred Cleanup

*Small items discovered during milestones and critical reviews; none warrants a full milestone.*

- [ ] Add a mutation test for `[matl_alpha]` modes 0–3 and `[light_enh_2]` field order to the kit (M-0006)
- [ ] Add a case-sensitivity probe (`[NIGHTMAPMODE]`, `$CUTEND`) to the kit (M-0006)
Note: Create or retire the milestone IDs M-0001 to M-0005 referenced by `docs/planning/BOARD.md` but absent from `docs/src/roadmap/` (M-0006) — done in M-0007
Note: Reconcile the BOARD's Ready/Backlog items with the specs already drafted (`.o3d`, `.x`, `.sco`, `.sli`, `.hof`, `.osc`, varlist, constfile, `org`, textures, map tiles) (M-0006) — done in M-0007
Note: Fill the empty root `README.md` and the empty phase README stubs under `docs/src/roadmap/` (M-0006) — done in M-0007
Note: Tick the Phase 0 items that exist on disk (ADR-0001/0002, GitHub workflows) or document why they stay open (M-0006) — done in M-0007
Note: Rename `docs/src/roadmap/phase N/` folders to the `phase-N` form used by `PROMPTS.md` and `SUMMARY.md`, then fix the 48 broken `SUMMARY.md` links (M-0006) — done in M-0007
- [ ] Decide whether to obtain the unofficial SDK intersection manual the wiki cites (not installed; legal status unchecked) (M-0006) — declined by delegated decision 2026-12-13 (not an owner decision); reopen only after a licence check (CLAUDE.md section 8, ADR-0002)
Note: Write the 36 chapters that `SUMMARY.md` lists as mdBook *draft chapters* — reconciled in freeze pass: 9 stubs created in Architecture/Contributing, 5 unwritten sections commented out (2026-10-06)
Note: Set a real date in ADR-0002 (`2026-10-04`) (M-0007 / freeze pass)
Note: Align the CI/Pages branch (`main`) with the repository's actual default branch (`master` locally) (F-014 — resolved 2026-10-08)
Note: Remove or replace the 0-byte `docs/crates/book.toml` (populated in M-0007)
- [x] Install `mdbook` and run `mdbook build docs` once to confirm the book builds with `create-missing = false` (M-0007; `docs/book.toml:23` sets it, build verified 2026-10-25; `9d41deec`)
Note: Replace bare `.unwrap()` with `?` in `parse_mesh` (`crates/opts-omsi/src/formats/x/parse.rs:388`) (F-001) — no .unwrap() left in crates/opts-omsi/src/formats/x/ (2026-10-25)
- [x] Audit and prune premature stub crates from workspace `members` in root `Cargo.toml` (F-002) — reviewed in M-0129, ADR-0015 keeps every crate (`e1e3a682`)
- [ ] Provide `opts_bevy::testing::TestAppBuilder` helper for headless `FixedUpdate` time stepping (F-003)
- [ ] Decompose monolithic parser (1,061 lines) and 546-line `from_text` function in `crates/opts-omsi/src/formats/scenery/sco.rs` (F-004) — file split 2026-10-19 (sco.rs 396 code lines plus 5 submodules, 2838b021); the per-family apply functions are still 100–201 code lines
- [ ] Refactor monolithic parsing functions (>80 lines) in `bus.rs`, `sli.rs`, `global.rs`, `tile.rs`, `model/parse.rs`, `paths.rs` (F-005)
- [x] Split `bus.rs` (583 lines) and `world_parse.rs` (689 lines) to comply with 500-line file limit (F-006) — bus.rs 490 code lines (58fa24ba); world_parse.rs (now crates/opts-omsi/tests/) 393 code lines; both under the 500-line-of-code rule
- [ ] Consolidate entity spawning boilerplate between `spawn` and `spawn_child` in `opts-gui` widgets (F-007)
- [x] Execute link normalization sweep across `docs/src/roadmap/README.md` and meta reports (F-011) — check_links.py: 0 broken links in 519 files (`8ab2a3db`)
- [ ] Reconcile stale Open Questions in promoted specifications (`o3d.md`, `x.md`, `bus.md`) into Resolved Questions (F-012) — status 2026-12-13: nothing on master answers the remaining open rows (`o3d.md` Q-007–Q-010, `x.md` Q-X04–Q-X06, `bus.md` U-001 and U-003); `x.md` Q-X03 is half answered and says where; `o3d.md` Q-012 is resolved inline (Addendum 14) but still listed in its open table
- [x] Integrate automated markdown link checker and mdBook validation step into CI workflow (F-015) — docs-links job in ci.yml (68bb7c6b); mdBook builds in deploy-docs.yml on docs pushes
- [x] Create `rust-toolchain.toml` (pinned to stable) and `.editorconfig` in repository root (F-016) — a54b900d (pinned to 1.97.1, not "stable")
- [x] Add `windows-latest` to GitHub Actions CI test matrix for cross-platform validation (F-017) — windows job in ci.yml (a54b900d, M-0042)
- [ ] Control protocol follow-ups (M-0043): `entity.*`/`resource.*`/`asset.*` via reflection or `bevy_remote`, `debug.*`, event streaming (`opts-cli watch`), vehicle-state snapshot on hot reload — sim.set_time done (opts-game/src/control_environment.rs); entity.*/resource.*/asset.*/debug.* are in the CLI table with no handler and answer `1007 UNSUPPORTED` ("not implemented in this build", `opts-bevy/src/control/channel.rs:33`); `opts-cli watch` exits with "needs the event stream" (`opts-cli/src/run.rs:173`)
- [x] **🔎 Scene Trace** — [M-0087](docs/src/roadmap/phase-5/M-0087.md) (`ee800adc`)
  - [x] Opt-in debug mode that records and logs which mesh is placed where (tile, record, file, position, materials, decode quality), with `trace.pick/tile/find` in the control protocol (R-30).

