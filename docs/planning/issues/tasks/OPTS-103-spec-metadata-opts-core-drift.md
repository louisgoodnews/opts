---
id: OPTS-103
type: task
title: "Correct the parser metadata of the format specs"
status: done
resolution: completed
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [18703f1a, 22672f1c]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-103: Correct the parser metadata of the format specs

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-103 (knowledge hub strategy, 2026-11-27) |
| **Severity** | minor (documentation; misleads readers who follow a parser row) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | done: metadata corrected and the decisions of 0095 applied (`18703f1a`, `22672f1c`) |

## Progress (2026-11-29)

Corrected: every "Parser Crate", "Parser Module" and "Code" metadata row that named `opts-core` or `opts_core::formats::*` in the 52 pages listed in the commit messages (`git log --grep OPTS-103`). Each row names the crate and module that hold the code, as found by grep in `crates/opts-omsi*` and `crates/opts-sim`, `opts-bevy`, `opts-repaints`, `opts-wav`. Pages with no parser name the placeholder crate (`opts-omsi-html`, `opts-omsi-oop`, ...) and say "none (spec only)". Status markers were not changed.

Left for the owner:

- `text/texture-cfg.md` is still 🟢. Its only reader is `opts-bevy/src/texture/cfg_flags.rs`, which reads three keywords. Decide 🟢 or 🟡.
- Prose mentions of `opts_core::formats::*` or `opts-core` were in 16 pages at that date (for example `fonts.md`, `o3d.md`, `humans.md`, `zug.md`, `tiles.md`, `hof.md`). They were not edited then; the 2026-11-30 prose commit corrected them (see its Progress), so the "Done when" grep is clean now.
- `text/misc-types.md`: `.ovh` has no reader in code (the `.bus` parser does not read it); the row now says "none (spec only)".
- `text/environment.md` names `.dsc` under `opts_omsi_weather`. No reader was found for `.dsc` (report 02, mismatch 8). The row keeps the original claim.
- Report 02 mismatches 1, 2, 4 and 5 are not closed in a new report.

## Progress (2026-11-30): spec prose

Prose corrected in `docs/src/formats` by the commit `docs(formats, OPTS-103): correct the opts-core mentions in the spec prose` (`git log --grep OPTS-103`). Before: 29 lines in 16 pages. After: 1 line in 1 page.

- (a) historical, kept: 1 line (`text/vehicles/osc.md`, the 2026-10-16 correction note).
- (b) a parser claim or a directive that named `opts-core`, corrected to the real crate and file: 21 lines in 15 pages. Each names a function confirmed by grep under `crates/opts-omsi*` (for example `OsnTime::parse`, `HumanProfile::parse`, `OftFile::parse`, `WeatherFile::parse`, `Timetables::load_dir`, `MapTrafficRule`, `spline_height_offset`, `SoundConfig::parse`, `SetvarCatalogue`, `PassengerCabin::parse`, `parse_paths`, `parse_bus`, the Zug reader). Where a page names no parser, the text says so.
- (c) a path or an example tool that is missing from the repo: 7 lines. The paths were corrected where a file exists (`crates/opts-omsi/tests/hof_corpus.rs`, `crates/opts-omsi-vehicles/data/setvar_families.json`); the example tools (`twin_cover`, `twin_ops`, `descramble_eval`, `spline_audit`, `crossing_audit`, `conn_audit`, `priority_probe`, `spline_vs_terrain`, `setvar_census`) are marked as not present in the repo. Existing corpus test paths were kept.

Check: `grep -rn "opts-core\|opts_core" docs/src/formats` gives 1 hit (the historical note in `osc.md`). The `grep -v "historical\|2026-"` variant of the check gives 0.

## Problem

`opts-core` is a 20-line facade over `opts-omsi` and its satellites (`crates/opts-core/src/lib.rs`; ADR-0014). Most format pages still name `opts-core` or `opts_core::formats::*` as the parser. Report 02 (`docs/knowledge/reports/02-format-coverage.md`, Structural finding and mismatches 1, 2, 4 and 5) finds:

- About 50 pages with the wrong crate. The pages that contain `opts-core` or `opts_core` number 53 in a literal search.
- Draft pages that name modules that do not exist: `textures.md` (`formats::texture`), `opl.md` (`formats::opl`), `scenery-scripts.md` (`formats::osc::scenery`), `predefined-variables.md` (`formats::osc::predefined`), `script-sets.md` (`formats::osc::set`).
- `misc-types.md` names `opts_core::formats::{ocu, amf, oop, olf}`, and `ovh` has no module of its own.
- `text/texture-cfg.md` is 🟢 and names `formats::texture_cfg`. The only reader, `opts-bevy/src/texture/cfg_flags.rs`, reads three keywords.
- Eight 🟢 pages whose module names drift from the code (`varnamelist`, `passengercabin_cfg`, `paths_cfg`, `model_cfg`, `sound_cfg`, `const`, `hof`, `bus`).

The terminology report (03, "Conflicting definitions" row 10) asks for the same correction.

## Goal

Every "Parser Crate" and "Parser Module" row names the crate and module that hold the code. `opts-core` appears only in a note that says it is a facade.

## Next

1. For each page in report 02's "Parser (found)" column, replace the metadata row with the real crate and module.
2. For the five draft pages that name missing modules, name the real location, or write "none" if no code exists.
3. Decide the status of `texture-cfg.md`. 🟢 needs the full keyword set read; if only three keywords are read, it becomes 🟡.
4. Keep historical mentions of `opts-core` only where a note says they are historical.

## Done when

- `grep -rln "opts_core::formats\|opts-core" docs/src/formats` returns only pages that carry an explicit historical note. Met 2026-11-30: only `text/vehicles/osc.md` (its 2026-10-16 correction note).
- For every metadata row changed, the named module resolves: a reviewer checks each with `grep` for the module name under `crates/opts-omsi*`. Met 2026-11-30 by a script over all Parser Crate/Module values: each crate name has a directory under `crates/`; 46 of 47 `crate::fn` names resolve by grep under the crate (the miss is the historical note in `osc.md`); the `src/texture/cfg_flags.rs` path resolves under `crates/opts-bevy`.
- `texture-cfg.md` status is decided and recorded in the page. Open 2026-11-30: the page is still 🟢 Specified while its Parser Module row says the reader reads three keywords. Met 2026-12-31: status set to 🟡 Draft, reason in the status row and in the "Keyword coverage" paragraph (reader arms at `crates/opts-bevy/src/texture/cfg_flags.rs:29-31`; `[terrainmapping]` has no reader). Open: the `[terrainmapping]` reader gap.
- Report 02 mismatches 1, 2, 4 and 5 are closed in a new report. Open 2026-11-30: the 2026-11-30 update of report 02 says mismatch 1 is "not addressed", and does not close 2, 4 or 5. Met 2026-12-31 in [docs/knowledge/reports/2026-12-31-format-mismatch-recheck.md](../../../knowledge/reports/2026-12-31-format-mismatch-recheck.md): 1 closed (107 metadata rows checked; one historical `opts-core` note left), 2 closed by downgrade (keyword gap open), 4 closed (named modules resolve; `.ovh` row corrected), 5 closed (five pages checked). Still open: mismatch 3 and 6 to 11 (not in scope), and `inventory.md:86` ✅ for `.rra`.

## Decision brief (2026-12-31)

### Q1. The `[terrainmapping]` keyword and the status of `texture-cfg.md`.

The page is now 🟡 Draft (recorded on 2026-12-31 per the ticket). The only reader arms are at `crates/opts-bevy/src/texture/cfg_flags.rs:29-31` (verified: `[moisture]`, `[puddles]`, `[surface]`). `[terrainmapping]` has no reader. Options: (a) keep 🟡 and state in the page that `[terrainmapping]` is out of scope; (b) add a reader for it (code, with the build rule). Recommendation: (a), because no milestone needs it (not checked, unverified).

Owner provides: the choice.

### Q2. `text/environment.md` names `.dsc` under `opts_omsi_weather` with no reader for map `.dsc` files.

The ticket keeps the original claim on purpose (line 37). Options: (a) narrow the row to "weather and chrono `.dsc` only" (benefit: true; cost: one row edit); (b) keep it. Recommendation: (a), and it matches OPTS-102 Q2.

### Q3. Left from the recheck: `inventory.md:86` shows ✅ for `.rra`, and mismatches 3 and 6 to 11 are not in scope.

The inventory page is not `misc-types.md`, so OPTS-104 does not fix it (OPTS-104 Done-when, last item). Owner decides whether to fix it under this ticket (recommended, one line) or in a new ticket. Mismatches 3 and 6 to 11 in report 02 remain open; owner decides whether they need a ticket (CLAUDE.md §11 says a new idea or problem gets its own ticket).

If the owner defers: the ✅ on `.rra` stays, and the report 02 mismatches stay open.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The page stays 🟡 and says that `[terrainmapping]` is out of scope; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Decision 2027-01-02: Narrow the row to weather and chrono `.dsc`; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q3.** Decision 2027-01-02: Fix `inventory.md:86` under this ticket; mismatches 3 and 6 to 11 get a ticket; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
  Follow-up: a new ticket is needed.

## Completion (2027-01-02)

2027-01-02 swarm b04: done. Done-when 1 to 4 were met on 2026-11-30 and 2026-12-31 (see above). Applied now (`22672f1c`): `texture-cfg.md` says `[terrainmapping]` is out of scope; the `environment.md` `.dsc` row is narrowed to the real readers; the `.rra` mark in `inventory.md` is `◐`; mismatches 3 and 6 to 11 are [OPTS-356](OPTS-356-report-02-mismatches-3-and-6-to-11.md).
