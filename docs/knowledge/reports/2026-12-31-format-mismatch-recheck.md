# Recheck of report 02 mismatches 1, 2, 4 and 5 (2026-12-31)

| Metadata | Value |
| :--- | :--- |
| **Report** | Recheck of [report 02](02-format-coverage.md), mismatches 1, 2, 4 and 5 |
| **Date** | 2026-12-31 |
| **Branch** | `agent/swarm-iss103` (M-0182); ticket [OPTS-103](../../planning/issues/tasks/OPTS-103-spec-metadata-opts-core-drift.md) |
| **Scope** | The four mismatches named above. Mismatches 3, 6 to 11 of report 02 are not rechecked here and stay as report 02 left them. |
| **Status** | Research and documentation. Changes in this commit: `texture-cfg.md` status, `misc-types.md` `.ovh` rows. No code changed. |

Report 02 is not edited. Its 2026-11-27 text and its 2026-11-30 update stay as they are; this report supersedes them for the four mismatches only.

---

## Result

| Report 02 mismatch | Result | Basis |
| :--- | :--- | :--- |
| 1. Systemic `opts-core` metadata | **Closed** | Section 1 |
| 2. `texture-cfg.md` is 🟢 with a module that does not resolve | **Closed by downgrade** to 🟡 Draft. The keyword gap that remains is **open** (section 2) | Section 2 |
| 4. `misc-types.md` names modules that do not exist | **Closed** for the named modules. The `.ovh` row was wrong and is corrected here (section 4) | Section 4 |
| 5. Draft pages name modules that do not exist | **Closed** for all five pages (section 5) | Section 5 |

### Still open after this recheck

- **`[terrainmapping]` has no reader.** The page's field reference lists it (312 files [C]); `crates/` contains no `terrainmapping` (grep, 0 hits). Open until a reader or a narrower page exists.
- **`.ovh` has no module of its own.** It is read through the `.bus` parser (section 4). Whether the `.bus` keyword set covers `.ovh` files in full is not checked here.
- **Mismatch 3 (name drift in eight 🟢 pages)** is not rechecked. It stays open.
- **`docs/src/formats/inventory.md:86`** still marks `.rra` with ✅. The inventory row is outside the `misc-types.md` page that OPTS-104 names, and it was not changed here.
- **Correction to OPTS-103's progress note (2026-11-29).** The note said `.ovh` has no reader in code and that the `.bus` parser does not read it. That is wrong: `opts-world-load` passes `.ovh` paths to `BusManifest::parse_bytes` (section 4). The note stays in the ticket as written; this report and the `misc-types.md` row are the corrected record.

---

## 1. Mismatch 1: `opts-core` in metadata rows

**Check.** Every `| **Parser Crate** |` and `| **Parser Module** |` row in `docs/src/formats/**/*.md` was read (107 rows). Each backticked token that starts with `opts-` or `opts_` was tested: a crate token must name a directory under `crates/`, and each identifier after the crate name must occur under that crate's `src/` (a text match, so it is a heuristic, not a path resolution). A second grep looked for `opts_core` and `opts-core` anywhere in `docs/src/formats`.

**Result.**

- `grep -rn "opts_core\|opts-core" docs/src/formats` gives one line: `docs/src/formats/text/vehicles/osc.md:9`, which is the historical note `(corrected 2026-10-16: there is no opts_core::formats::osc)`. Its parser row names `opts_sim::script`.
- The row check flagged two tokens. One is the same `osc.md:9` note. The other is `docs/src/formats/textures.md:7`, where `opts-omsi-*` is a wildcard in prose, not a crate name.
- The 2026-11-30 update of report 02 said the systemic mismatch was "not addressed". It was addressed by commit `18703f1a` (OPTS-103 prose) and by the earlier OPTS-103 metadata commits, so the 2026-11-30 statement is out of date.

**Verdict: closed.** The heuristic has limits: it matches an identifier anywhere under the crate's `src/`, so it can pass a name that exists in the wrong module. That is why the module rows of section 4 and 5 were checked by hand.

## 2. Mismatch 2: `text/texture-cfg.md` is 🟢 with a keyword gap

**Evidence (file:line).**

- The reader is `crates/opts-bevy/src/texture/cfg_flags.rs`. Its `parse` match has arms for `"[moisture]"` (line 29), `"[puddles]"` (line 30) and `"[surface]"` (line 31) only. Lines 1 to 3 of the same file's module doc name the same three keywords.
- `crates/opts-bevy/src/texture.rs:12` declares `pub mod cfg_flags;`, so the module named in the page's Parser Module row exists.
- The page's Field Reference table lists four keywords, including `[terrainmapping]` (312 uses [C]). No file under `crates/` contains `terrainmapping`.

**Action in this commit.** The status was changed from 🟢 Specified to 🟡 Draft, and the reason is written in the status row and in a "Keyword coverage" paragraph of the page. Last Updated is 2026-12-31.

**Basis for the status.** M-0004 (`docs/src/roadmap/phase-1/M-0004.md`, acceptance 4) says a spec is 🟡 Draft until the maintainer review and the relevant mutation tests are done, and that 🟢 requires the high-priority Open Questions to be resolved. The page has no high-priority open question. But the 🟢 claim covers a keyword that no reader handles, and OPTS-103 (Next 3) sets the rule that such a page is 🟡. Promotion back to 🟢 needs the maintainer, not this agent.

**Verdict: closed by downgrade.** The `[terrainmapping]` gap itself is open (section "Still open").

## 3. (Not rechecked) Mismatch 3

Name drift in `varnamelist`, `passengercabin_cfg`, `paths_cfg`, `model_cfg`, `sound_cfg`, `const`, `hof` and `bus`. Not in the four mismatches of this recheck. Open.

## 4. Mismatch 4: `text/misc-types.md` module claims

Report 02 said the page named `opts_core::formats::{ovh, hum, cti, oft, otp, owt, oop, olf, ocu, zug, amf}`. The page now names the following. Each was checked against the code:

| Named in the page | Found at |
| :--- | :--- |
| `opts_omsi_text::formats::{cti, oft, ticketpack, humans}` | `crates/opts-omsi-text/src/formats/mod.rs:4, 7, 9, 11` (`cti`, `oft`, `ticketpack`, `humans`) |
| `opts_omsi_weather` (`.owt`) | `crates/opts-omsi-weather/src/parse.rs` |
| `opts_omsi_scenery::formats::trains::zug` | `crates/opts-omsi-scenery/src/formats/mod.rs:7` (`pub mod trains;`), `crates/opts-omsi-scenery/src/formats/trains/zug.rs` |
| `opts_omsi_oop::parse`, `opts_omsi_olf::parse`, `opts_omsi_ocu::parse`, `opts_omsi_rra::parse`, `opts_omsi_amf::parse`, `opts_omsi_rdy::parse` | one reader crate each: `crates/opts-omsi-{oop,olf,ocu,rra,amf,rdy}/` (OPTS-110 to OPTS-115) |

**The `.ovh` row was wrong and is corrected in this commit.** The row said `.ovh`: "none (spec only)". The code reads `.ovh` files as vehicle manifests:

- `crates/opts-world-load/src/rail/ai/variants.rs:40` accepts vehicle names ending in `.ovh` and calls `load_spec`.
- `crates/opts-world-load/src/rail/spec.rs:50` (`parse_unit`) calls `BusManifest::parse_bytes(&std::fs::read(path)…)` on that path.
- `BusManifest::parse_bytes` is defined at `crates/opts-omsi-vehicles/src/formats/vehicles/bus/parse.rs:79`.

The corrected row names the crate `opts-omsi-vehicles` and says `.ovh` has no module of its own. The `.ovh` section of the page already said it shares the `.bus` parser.

**Verdict: closed** for the named modules. The `.ovh` part is corrected, and what remains open is listed above.

## 5. Mismatch 5: five draft pages naming modules that do not exist

| Page (report 02 named) | Metadata now names | Check |
| :--- | :--- | :--- |
| `textures.md` (`formats::texture`) | `opts-bevy/src/texture/` (`dds_image.rs`, `decode.rs`); crate row "none under `opts-omsi-*`" | Files exist under `crates/opts-bevy/src/texture/`; `crates/opts-bevy/src/texture.rs:12` |
| `text/opl.md` (`formats::opl`) | "none (no module exists)" | `grep -rlw opl crates --include=*.rs`: 0 files. Stated correctly. |
| `text/scenery-scripts.md` (`formats::osc::scenery`) | `opts_sim::script::load_scenery_scripts` | `crates/opts-sim/src/script/mod.rs:28` re-exports it from `load` (`crates/opts-sim/src/script/load.rs:111`) |
| `text/vehicles/predefined-variables.md` (`formats::osc::predefined`) | `opts_sim::script::inputs` | `crates/opts-sim/src/script/mod.rs:12` (`pub mod inputs;`) |
| `text/vehicles/script-sets.md` (`formats::osc::set`) | `opts_sim::script::{load_script_files, load_scenery_scripts}` | `crates/opts-sim/src/script/mod.rs:28`; `load.rs:48` |

**Verdict: closed.** No page in `docs/src/formats` still names `formats::texture`, `formats::opl`, `formats::osc::*` or `opts_core::formats::*` (grep, section 1).

---

## Commands run

- `python3 scripts/knowledge_check.py` before the change: exit 1, `32 finding(s): fresh 32`. Result after the change is in the ticket commit message and the hand-back.
- Row scan and grep checks: described in sections 1, 4 and 5. They are read-only scripts kept outside the repository.
- `python3 scripts/crate_graph.py --check`: `crate graph: 134 crates, 0 differences`, exit 0 (used by OPTS-104).
