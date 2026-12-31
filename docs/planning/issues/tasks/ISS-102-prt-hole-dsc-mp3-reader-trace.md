---
id: ISS-102
type: task
title: "Trace the readers of .prt, .hole, .dsc and .mp3"
status: in-progress
resolution: null
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [e8cd905d]
labels: []
created: 2026-11-27
updated: 2026-12-25
---

# ISS-102: Trace the readers of .prt, .hole, .dsc and .mp3

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-102 (knowledge hub strategy, 2026-11-27) |
| **Severity** | major (`.prt` covers about 16,000 tile companion files) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | in progress: traced 2026-11-29 (`e8cd905d`, verdicts below, [note](../../../dev/research/iss102-readers-2026-11-29.md)); runtime questions open |

## Problem

Report 02 (`docs/knowledge/reports/02-format-coverage.md`, Coverage matrix and Code-vs-spec row 8) finds no reader for four extensions. The check was a literal search of the crates for each extension.

- `.prt`: listed under `map/tiles.md`. 16,071 files in the 2026-11-27 census (report 01), 13,344 in the 2026-10-04 inventory. No literal match.
- `.hole`: listed under `map/tiles.md`. 260 files in the census, 147 in the inventory. No literal match.
- `.dsc`: listed under `map/global-cfg.md` and `misc-types.md`. 943 files in the census. No literal match.
- `.mp3`: no spec and no parser. 18 files. The inventory says it is "referenced like WAV", which is not evidence that OMSI loads it.

A literal search misses a reader that builds a file name from a stem, a suffix list or a constant. "No reader" is therefore not yet established; the status is "not traced".

## Goal

Each of the four has a traced status: a reader cited by file and line, or "no reader after tracing the loaders named here".

## Next

1. For `.prt` and `.hole`: trace the tile loaders (`opts-omsi-map` tile module, and the tile loading in `opts-world-load` and `opts-bevy`), looking for a sibling-file rule that builds the name from the tile's stem.
2. For `.dsc`: trace the environment and weather loaders (`opts-omsi-text` `envir`, `opts-omsi-weather`, and `opts-game`), and the situation loader.
3. For `.mp3`: trace the sound lookup (`opts-world-load` `lookup/files.rs`, and sound loading in `opts-game`).
4. Update `tiles.md`, `global-cfg.md`, `misc-types.md` and `wav.md` with the result, each with its tag.
5. Where the result depends on how OMSI behaves, a behavioural test with our own fixture decides it (ADR-0002 §1).

## Done when

- Each of the four extensions has a recorded status: reader with file and line, or "no reader after tracing: <loaders list>".
- The four spec rows that name these extensions match their status.
- A new report records the trace and closes report 02 Code-vs-spec row 8.
- A reviewer checks one traced reader against its line.

## Verdicts (2026-11-29)

Full method, evidence and open questions: `docs/dev/research/iss102-readers-2026-11-29.md`.

- `.prt` (`tile_<x>_<y>.map.prt`): (b) not read by OPTS code. No `prt` join in non-test code; the nearest sibling join is `.terrain` at `crates/opts-world-load/src/tile_ground/terrain.rs:35`.
- `.hole` (`*.o3d.hole`): (b) not read by OPTS code. No `hole` reference; the mesh loader reads `.o3d` only (`crates/opts-bevy/src/loader.rs:47`).
- `.dsc`: (a) read for `Weather/*_<LANG>.dsc` (`crates/opts-omsi-weather/src/folder.rs:155-171`, called via `crates/opts-bevy/src/weather/catalogue.rs:86-88`) and `Chrono_<LANG>.dsc` (`crates/opts-omsi-map/src/formats/chrono/entry/scan.rs:67-68`). (b) not read for map-level `global_<LANG>.dsc` and vehicle `.dsc`.
- `.mp3`: (b) not read by OPTS code. No extension list; sound clips are decoded as WAV only (`crates/opts-game/src/audio_content.rs:21-25`). No config in the scanned set names a `.mp3` (0).

Runtime questions (c): whether OMSI itself opens `.map.prt`, `.o3d.hole`, `global_<LANG>.dsc` or an MP3 needs a log of opened paths from a live game; the `.prt`/`.hole`/`.dsc` config-name counts were not completed.

The report 03 reference `folder.rs:22` is wrong; the reader is at lines 155-171.

## Research (2026-12-24)

[Research note](../../../dev/research/iss102-2026-12-24.md). The spec pages do not carry the 2026-11-29 verdicts. Non-test code has no reader for `.prt`, `.hole` or `.mp3`, and reads `.dsc` only for weather and chrono files; the runtime question stays open.
