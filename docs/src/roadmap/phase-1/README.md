# 📝 Phase 1: OMSI Format Specification

*Goal: Completely document the OMSI 2 file formats and asset pipeline before writing a single Rust parser.*

**Status:** 🟡 Nearly complete: 11 of 12 milestones done; 20 specs 🟢 Specified, 23 🟡 Draft; GTFS notes written (`a01ee2a7`, M-0004); maintainer review open

The checklist for this phase lives in the [roadmap](../README.md); this page lists its milestones.

## Milestones

- [M-0001 — Vehicle Text Format Specifications](M-0001.md) — 🟢 Complete (maintainer review done 2026-10-07)
- [M-0002 — Binary Mesh Format Specifications](M-0002.md) — 🟢 Complete
- [M-0003 — World Format Specifications](M-0003.md) — 🟢 Complete (the first-object tutorial moved to the Phase 3 track)
- [M-0004 — Transit Data Specifications](M-0004.md) — 🟡 In Progress (all deliverables written incl. GTFS notes `a01ee2a7`; maintainer review open)
- [M-0005 — Script Format Specifications](M-0005.md) — 🟢 Complete (maintainer review done 2026-10-07)
- [M-0006 — Community Wiki Cross-Check & Spec Overhaul](M-0006.md) — 🟢 Complete
- [M-0007 — Documentation Drift Repair](M-0007.md) — 🟢 Complete
- [M-0008 — Script Reference](M-0008.md) — 🟢 Complete
- [M-0009 — Repaint System](M-0009.md) — 🟢 Complete
- [M-0010 — Engine & Environment Configs](M-0010.md) — 🟢 Complete
- [M-0011 — Passenger Content](M-0011.md) — 🟢 Complete
- [M-0012 — Chrono and Map Variants](M-0012.md) — 🟢 Complete

> Status words: *drafted* means the spec file exists with Provenance and Open Questions; it is not yet 🟢 Specified.

## Checklist

*Mirrored from the [roadmap](../README.md), which is canonical; update it there first.*

*Goal: Completely document the OMSI 2 file formats and asset pipeline before writing a single Rust parser. This phase produces the specification that `opts-core` will implement.*

*Status 2026-10-25: every planned format is drafted; 20 pages are 🟢 Specified (o3d, x, sco, sli, lists, texture-cfg, org, money, humans, zug, bus, model_cfg, paths_cfg, passengercabin_cfg, sound_cfg, hof, osc, varnamelist, const, setvars) and 23 remain 🟡 Draft (among them tiles, global-cfg, timetables, textures, cfg, misc-types). Clean-room method unchanged: no executables inspected.*

Note: **📄 Text Config Formats** — drafted *(parsers are hand-written; `nom` is declared in the workspace but unused)*
  - [x] [`formats/text/sco.md`](../../formats/text/sco.md), [`sli.md`](../../formats/text/sli.md) + [corpus audit](../../formats/text/sco-sli-audit.md) (47 undocumented `.sco` keywords, misspelled aliases, BOM/encoding findings).
  - [x] [`formats/text/vehicles/bus.md`](../../formats/text/vehicles/bus.md), [`cfg.md`](../../formats/text/cfg.md), model/paths/passengercabin/sound configs.
  - [x] [`formats/text/vehicles/hof.md`](../../formats/text/vehicles/hof.md), [`osc.md`](../../formats/text/vehicles/osc.md), [`varnamelist.md`](../../formats/text/vehicles/varnamelist.md), [`const.md`](../../formats/text/vehicles/const.md) + [vehicle-side corpus audit](../../formats/text/vehicles/vehicle-corpus-audit.md) (UTF-16 hofs, undocumented `$` functions, duplicate varlist names).
  - [x] [`formats/text/org.md`](../../formats/text/org.md): number/registration lists.
  - [x] [`formats/text/misc-types.md`](../../formats/text/misc-types.md): `.ovh`, `.hum`, `.cti`, `.oft`, `.otp`, `.owt`, `.oop`, `.olf`, `.ocu`, `.zug`, `.amf`, `.rdy`, backups.
  - [x] [`formats/text/texture-cfg.md`](../../formats/text/texture-cfg.md): `*.bmp.cfg` surface/moisture/puddle properties.
Note: **🗺️ Map & Scenario Files** — drafted
  - [x] [`formats/map/global-cfg.md`](../../formats/map/global-cfg.md): `global.cfg`, `laststn.osn`, `.dsc` (UTF-16LE pitfall).
  - [x] [`formats/map/tiles.md`](../../formats/map/tiles.md): `tile_<x>_<y>.map` (object/spline records), `.terrain` height grid, `.water`, `.LM.bmp`, `.prt`, `.hole`, `.surf`.
  - [x] [`formats/map/lists.md`](../../formats/map/lists.md): AI lists, unscheduled traffic, parked/human/driver/registration lists, holidays, time zone, signal routes.
  - [x] [`formats/map/timetables.md`](../../formats/map/timetables.md): `Chrono.cfg`, `.ttl`, `.ttp`, `.ttr`, bus stops, station links.
Note: **🔢 Binary Formats** — 🟢 Specified *(parsers are hand-written; `binrw` is declared but unused)*
  - [x] [`formats/binary/o3d.md`](../../formats/binary/o3d.md) + [chunk reference](../../formats/binary/o3d-chunks.md): layout confirmed on 165,695 of 165,750 non-empty files; field semantics and coordinate space confirmed by mutation testing [M]. 🟢 Specified.
  - [x] Annotated hex breakdown of a simple `.o3d` (self-authored sample in `o3d.md`).
  - [x] [`formats/binary/x.md`](../../formats/binary/x.md): legacy DirectX `.x` (text and binary variants); frame matrix, material ref, and quad triangulation confirmed by mutation testing [M]. 🟢 Specified.
Note: **🔊 Format inventory & audio analysis** — [`formats/inventory.md`](../../formats/inventory.md) (619,821 files, 122 extensions, coverage per extension), full [`.wav` analysis`](../../formats/wav.md) (42,375 files: variants, chunks, robustness findings, config references) and nine small stubs (`.dat`, `.xsli`, `.itx`, `.ipr`, `.kyb`, `.kennz`, `.html`, `.off`, `.sichtbar`/`.unsichtbar`) (2026-10-04)
Note: **🌐 Community cross-check** — [`formats/community-crosscheck.md`](../../formats/community-crosscheck.md): reconciles the drafts with the public OMSI community wiki (facts only, CC BY-SA attribution); resolves several open questions (`$msg`, `[rendertype]`, surface types 0–16, `.surf`) and records conflicts (`[matl_alpha]` value distribution differs from `sco.md`, UTF-16 hofs, keyword case).
Note: **🌐 Wiki Cross-Check & Spec Overhaul** — milestone [M-0006](M-0006.md) (complete 2026-10-04; 31 pages, 19 specs updated)
Note: **🕳️ Documentation Gap Closure** — from [`formats/gap-analysis.md`](../../formats/gap-analysis.md) (all complete 2026-10-04)
  - [x] [M-0008](M-0008.md) Script Reference — predefined variables and callbacks (`program/`), script sets, scenery scripts, manual review
  - [x] [M-0009](M-0009.md) Repaint System — `.cti` / `[CTC]` chain
  - [x] [M-0010](M-0010.md) Engine & Environment Configs — `envir.cfg`, weather, scenarios, inputs, `.opl`
  - [x] [M-0011](M-0011.md) Passenger Content — ticket packs, money, fonts
  - [x] [M-0012](M-0012.md) Chrono and Map Variants
Note: **🧪 Mutation-Test Round (needs OMSI)** — binary mesh round complete (2026-10-05); map-side round complete (2026-10-08)
  - [x] Run `CHECKLIST.md` (now also covers the axis prediction in `o3d.md` Addendum 2: Y up, Z longitudinal); folded results into `o3d.md` (Q-004 material groups, Q-005 axes/winding/UV, Q-006 matrix, Q-001–003 header) and `x.md` (Q-X01 frame matrix, Q-X02, Q-X07, Q-X08). Both promoted to 🟢 Specified.
  - [x] Design and execute Mutation Kit 2 for the map & scenery side: `[spline]` field layout and axis order (Q-M02 resolved), `[object]` pitch/roll orientation (Q-M03 resolved), texture fallback chain (`.bmp` $\to$ `.dds` exclusive, Q-TX01 resolved), tile dimensions (Q-M01 confirmed), and alpha blending modes (Q-TX03 confirmed).
Note: **🖼️ Texture Formats** — drafted
  - [x] [`formats/textures.md`](../../formats/textures.md): `.dds` / `.bmp` / `.tga` / `.png` / `.jpg` usage over 202,000 files (A8 ground masks, extension-vs-content mismatches, `.dds` name fallback, RLE TGA, V4/V5 BMP headers). Alpha semantics (Q-TX03) and name resolution (Q-TX01) verified by Mutation Kit 2.
Note: **📐 Coordinate Systems & Math**
  - [x] `docs/src/architecture/coordinates.md`: OMSI's axes/handedness mapped to Bevy (completed 2026-10-05, Q-M01 blocker noted).
- [ ] **✅ Review & Promotion**
  - [ ] Maintainer review of all 🟡 drafts; promote to 🟢 once the high-priority open questions of that spec are resolved.
  - [x] Add the missing index pages referenced by `SUMMARY.md` (`formats/overview.md`, `formats/text/README.md`, `formats/binary/README.md`) — done in M-0007.
  - [ ] Confirm the drafts' provenance sections against [ADR-0002](../../adr/0002-clean-room-policy.md) (clean-room policy).
- [ ] **📚 Only shallowly covered:** `.osn` field meanings (only the `[time]` block is specified and read, M-0070), the purpose of `.rra`/`.surf`/`.prt` caches, and vehicle `.dsc` fragments. Tool files (`.pdn`, `.sfk`, `.blend`, …) and `.dll` plug-ins are intentionally not specified.
- [x] **📚 Format specification milestones** — [M-0001](M-0001.md), [M-0002](M-0002.md), [M-0003](M-0003.md) and [M-0005](M-0005.md) are complete (file: `9d8771ad`)
- [ ] **🚏 Transit data specifications** — [M-0004](M-0004.md) (in progress; all deliverables written incl. GTFS notes `a01ee2a7`; maintainer review of Draft pages open)
