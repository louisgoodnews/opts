---
id: OPTS-102
type: task
title: "Trace the readers of .prt, .hole, .dsc and .mp3"
status: blocked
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
updated: 2027-01-02
---

# OPTS-102: Trace the readers of .prt, .hole, .dsc and .mp3

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-102 (knowledge hub strategy, 2026-11-27) |
| **Severity** | major (`.prt` covers about 16,000 tile companion files) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: the count of config files that name `.dsc`, `.prt` and `.hole` (decision 0095, OPTS-102 Q2) needs the OMSI install, which is not on this machine |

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

## Decision brief (2026-12-31)

### Q1. Do OPTS or OMSI open `.prt` and `.hole` at all?

Verdict (b): no OPTS reader. The nearest sibling join for `.prt` is `.terrain` (`crates/opts-world-load/src/tile_ground/terrain.rs:35`, cited by the ticket). The mesh loader reads `.o3d` only (`crates/opts-bevy/src/loader.rs:47`, verified). Whether OMSI itself opens them needs a live log (question (c) in the ticket). `.prt` covers 16,071 files (census) and is the largest open item.

Options:
- (a) Record "no OPTS reader" and mark OMSI's use ❓, with no runtime test. Benefit: cheap and true. Cost: the spec may be wrong about what OMSI needs. Risk: low for OPTS, since it builds tiles from `.map`.
- (b) Run a live log of opened paths. Benefit: settles OMSI's use. Cost: a game run; the log is a tool output, so ADR-0002 §1 applies. Risk: low.

Recommendation: (a) now. (b) only if a `.prt` or `.hole` is needed for correct rendering.

Owner provides: a yes to (a), or a game run for (b).

### Q2. Does any `.dsc` reader cover global and vehicle files?

Verdict: read for weather and chrono files (`crates/opts-omsi-weather/src/folder.rs:155-171`, verified; `crates/opts-omsi-map/src/formats/chrono/entry/scan.rs:67-68`, cited). Not read for map-level `global_<LANG>.dsc` or vehicle `.dsc`. The counts for these configs were not completed (ticket verdicts). Options: (a) complete the config-name count (cheap, docs-only), then decide; (b) decide now that map and vehicle `.dsc` are out of scope. Recommendation: (a).

Owner provides: a yes to (a); then the decision on the result.

### Q3. `.mp3`: keep in the spec, or remove?

No config in the scanned set names a `.mp3` (0). Sound clips are decoded as WAV only (`crates/opts-game/src/audio_content.rs:21-25`, verified). Options: (a) record "not read, no config uses it" and drop `.mp3` from the sound spec; (b) keep it as ❓. Recommendation: (a), with the 18 files noted as unexplained.

Owner provides: the choice.

If the owner defers: the four rows keep the traced statuses above, and the runtime questions stay open.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Record "no OPTS reader"; OMSI's use is ❓; no runtime test; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Decision 2027-01-02: Finish the count of config names, then decide; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q3.** Decision 2027-01-02: Record "not read, no config uses it" and drop `.mp3` from the sound spec; note the 18 files; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Blocked (2027-01-02)

2027-01-02 swarm b04: blocked, the count of config files that name `.dsc`, `.prt` and `.hole` (decision 0095, OPTS-102 Q2) needs the OMSI install, which is not on this machine

- [x] Status of the four extensions with loaders, and report 02 row 8: [report 08](../../../knowledge/reports/08-reader-trace.md) (`22672f1c`).
- [x] Spec rows: `tiles.md`, `global-cfg.md`, `wav.md` (`.mp3` dropped, decision Q3), `inventory.md` (`22672f1c`).
- [x] Reviewer check of one traced reader: `crates/opts-omsi-weather/src/folder.rs:155-171`.
- [ ] The config-name count, then the decision on map and vehicle `.dsc`.
