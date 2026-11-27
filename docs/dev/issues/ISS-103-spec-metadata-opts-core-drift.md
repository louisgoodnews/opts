# ISS-103: Correct the parser metadata of the format specs

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-103 (knowledge hub strategy, 2026-11-27) |
| **Severity** | minor (documentation; misleads readers who follow a parser row) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | open, reported 2026-11-27; not started |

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

- `grep -rln "opts_core::formats\|opts-core" docs/src/formats` returns only pages that carry an explicit historical note.
- For every metadata row changed, the named module resolves: a reviewer checks each with `grep` for the module name under `crates/opts-omsi*`.
- `texture-cfg.md` status is decided and recorded in the page.
- Report 02 mismatches 1, 2, 4 and 5 are closed in a new report.
