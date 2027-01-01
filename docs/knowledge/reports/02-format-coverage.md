# 02 — OMSI Format Coverage Audit

| Metadata | Value |
| :--- | :--- |
| **Report** | 02 (knowledge hub, research phase) |
| **Branch** | `agent/kb-coverage` (from `master`) |
| **Date** | 2026-11-27 |
| **Scope** | Spec pages under `docs/src/formats/`, parser code in `crates/opts-omsi*` and `crates/opts-core`, install inventory in `docs/src/formats/inventory.md` |
| **Status** | Research, read-only. No code, spec or install file was changed. |

---

## Update 2026-11-30

This section supersedes the rows named below. The original 2026-11-27 text is unchanged. Each status was checked against `integration` (`8dd1502f`): the reader crate's `lib.rs` exists, and the commit is the last one that touched that crate (`git log --oneline -1 -- crates/<crate>`). The spec status comes from the page's own status line.

### Readers merged since 2026-11-27

All 15 reader commits are ancestors of `integration`. None of the 15 crates has a `todo!`, `unimplemented!` or placeholder body. The one match in `opts-omsi-dat` is a doc comment about an installer stub.

| Extension | Report 02 said (2026-11-27) | Now (2026-11-30) | Reader crate | ISS | Reader commit | Spec status now |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `.rdy` | Spec only, no reader | Read; delegates to the `.o3d` reader | `opts-omsi-rdy` | OPTS-110 | `109c448a` | Draft (misc-types header) |
| `.rra` | ✅ in misc-types, no reader | Read (BMP, keyword text and OLE2 families) | `opts-omsi-rra` | OPTS-111 | `f2b034ce` | Draft (misc-types header) |
| `.ocu` | Spec only, no reader | Read | `opts-omsi-ocu` | OPTS-112 | `3a0cf23d` | 🟡 Draft |
| `.amf` | Spec only, no reader | Read | `opts-omsi-amf` | OPTS-113 | `a8088ec9` | 🟡 Draft |
| `.oop` | Spec only, no reader | Read | `opts-omsi-oop` | OPTS-114 | `d66abe69` | 🟡 Draft |
| `.olf` | Spec only, no reader | Read | `opts-omsi-olf` | OPTS-115 | `8559dad1` | 🟡 Draft |
| `.html` | Stub, no reader | Read (structural reader for `Tutorials/` files) | `opts-omsi-html` | OPTS-116 | `bd5ffc6e` | 🟡 Draft (was stub) |
| `.kyb` | Stub, no reader | Read | `opts-omsi-kyb` | OPTS-117 | `f33bc2d1` | 🟡 Draft (was stub) |
| `.off` | Stub, no reader | Read | `opts-omsi-off` | OPTS-118 | `e131497a` | 🟡 Draft (was stub) |
| `.xsli` | Stub, no reader | Read | `opts-omsi-xsli` | OPTS-119 | `2df4f6df` | 🟡 Draft (was stub) |
| `.itx` | Stub, no reader | Read | `opts-omsi-itx` | OPTS-120 | `475545d2` | 🟡 Draft (was stub) |
| `.ipr` | Stub, no reader | Read | `opts-omsi-ipr` | OPTS-121 | `f38bc613` | 🟡 Draft (was stub) |
| `.kennz` | Stub, no reader | Read | `opts-omsi-kennz` | OPTS-122 | `1c143998` | 🟡 Draft (was stub) |
| `.sichtbar`, `.unsichtbar` | Stub, no reader | Read (both extensions) | `opts-omsi-sichtbar` | OPTS-123 | `fed7bf18` | 🟡 Draft (was stub) |
| `.dat` | Stub, no reader | Read | `opts-omsi-dat` | OPTS-124 | `c6c46db0` | 🟡 Draft (was stub) |

### Rows resolved by the OPTS-102 trace (2026-11-29)

Source: `docs/dev/research/iss102-readers-2026-11-29.md`. This is a research note and adds no reader.

| Extension | Report 02 said | Now | Evidence |
| :--- | :--- | :--- | :--- |
| `.dsc` | Unverified, no reader matched | **Partly read.** `Weather/*_<LANG>.dsc` by `opts-omsi-weather` (`folder.rs:155`); `Chrono_<LANG>.dsc` by `opts-omsi-map` chrono (`entry/scan.rs:68`). `global_<LANG>.dsc` and vehicle `.dsc` have no reader. | Suffix tests in the two crates |
| `.prt` | Unverified, no reader matched | **Not read by OPTS code.** The tile loader reads `.terrain` and `.water` only. | No `prt` join in non-test code |
| `.hole` | Unverified, no reader matched | **Not read by OPTS code.** The mesh loader reads `.o3d` only. | No `hole` join in non-test code |
| `.mp3` | Gap, no spec, no parser | Unchanged: still no reader and no spec page. The inventory note "referenced like WAV" is not supported by the config files checked. | No `mp3` in `crates/`; `opts-game/src/audio_content.rs:21-25` decodes WAV only |

### Rows and claims this update makes stale

- **Matrix rows:** the 15 extension rows above, and the `.dsc`, `.prt` and `.hole` rows.
- **Spec status table:** the Stub group (9 pages: `dat`, `html`, `ipr`, `itx`, `kennz`, `kyb`, `off`, `sichtbar`, `xsli`). These pages are now 🟡 Draft, not stub.
- **Mismatch 7** (spec-only `.rdy`, `.rra`, `.ocu`, `.amf`, `.oop`, `.olf`): no longer true.
- **Mismatch 8** (`.prt`, `.hole`, `.dsc` unverified): resolved as above.
- **Mismatch 11** (stubs with no reader anywhere): no longer true for the nine stub types.
- **Uncovered file types, section B** (spec page, parser missing): the `.html`, `.rdy`, `.oop`, `.olf`, `.rra`, `.amf`, `.ocu`, `.itx`, `.ipr`, `.off`, `.xsli`, `.sichtbar`, `.kennz`, `.kyb` and `.dat` entries. Section A still lists `.mp3`. The backup and tool types there were not in scope.
- **Open question on readers** (whether `.prt`, `.hole` and `.dsc` have a reader at all): answered by the OPTS-102 trace.
- **Counts** from the newer ISS files and `misc-types.md`, which differ from the 2026-11-27 inventory figures: `.rdy` 8,198 (report: 5,590), `.rra` 74 (report: 36), `.amf` 43 (report: 22), `.prt` 16,071 (report: 13,344), `.hole` 260 (report: 147). These were not re-counted for this update.

### Claims that stay open

- **OMSI's own use of the types.** Whether OMSI opens `.prt`, `.hole` or `.mp3` files, and whether it reads `global_<LANG>.dsc` or vehicle `.dsc` files, cannot be shown from the repository. OPTS-102 names the runtime trace that would settle it.
- **`.rdy` cache need.** Whether OMSI regenerates a missing cache (`misc-types.md` Q-MS07) is open.
- **Field meanings.** Still open for `.dat`, `.kyb` (indices), `.off`, `.itx` (purpose and consumer), `.ipr` (date meaning), `.rra` (purpose, Q-MS06) and `.html`. The readers parse the structure; the meanings are not established.
- **Behaviour in OMSI.** Not tested for `.html`, `.kennz` and `.sichtbar`, as the spec pages say. The `.olf` reader parses 40 of 42 files; the 2 unparsed files are listed in the `olf` spec.
- **`.mp3` in OMSI** remains the largest unanswered item in this group.
- **Systemic `opts-core` metadata mismatch** (mismatch 1): not addressed by this update.

### Mismatch between reader status and ISS files

Twelve ISS files still say the reader is not yet merged, or is awaiting a fast-forward. The reader commits are in `integration`, so the ISS status lines are stale (the code is not):

- OPTS-110 (`rdy`), OPTS-111 (`rra`), OPTS-112 (`ocu`, "awaiting ... fast-forward into `integration`"), OPTS-115 (`olf`), OPTS-116 (`html`), OPTS-117 (`kyb`), OPTS-118 (`off`), OPTS-119 (`xsli`), OPTS-120 (`itx`), OPTS-121 (`ipr`), OPTS-123 (`sichtbar`), OPTS-124 (`dat`).

No other reader conflicts with its ISS file. OPTS-113 (`amf`) and OPTS-114 (`oop`) have no merge claim and match the code.

---

## Scope and method

- **Spec side.** All 64 Markdown files under `docs/src/formats/` were read for their status line and the "Parser Crate" / "Parser Module" metadata rows. "Open Questions" tables were counted by row.
- **Code side.** Parser modules were located by listing the `.rs` files of `crates/opts-omsi`, `opts-omsi-text`, `opts-omsi-binary`, `opts-omsi-map`, `opts-omsi-scenery`, `opts-omsi-vehicles`, `opts-omsi-sound`, `opts-omsi-timetable`, `opts-omsi-weather`, `opts-omsi-ailist` and `opts-omsi-scan`. Extension literals (`".ovh"`, `"otp"` and so on) were grepped across all crates. This is a text-level check, not a build or test run.
- **Consumers.** A crate counts as a consumer when one of its `.rs` files names a format module through a path (`formats::X`, `opts_omsi*::X`, `setvars::`). The per-crate counts below are file counts from that scan and are approximate. Plain word matches were excluded because words such as `map`, `text` and `tile` collide with ordinary identifiers.
- **Install.** Only `docs/src/formats/inventory.md` was used for counts and example paths. The install itself was not opened (ADR-0002). Install counts date from the inventory run of 2026-10-04.
- **Clean-room.** Only repository documents and Rust sources were read. No OMSI binary was inspected.

### Structural finding that affects every row

`opts-core` is no longer a parser crate. Its `lib.rs` says it is a "temporary facade over opts-omsi and opts-l10n" (ADR-0014, Phase 13). The real parsers live in `opts-omsi` and its satellite crates. Most spec pages still name `opts-core` and `opts_core::formats::*` in their metadata rows. The matrix below records the real location. This is treated as a single systemic mismatch and is not repeated per row.

---

## Spec status table

Status markers are as written in each page's status line. "Stub" means the page was written by the P-100 reconnaissance pass and is observation only. "Parser (as stated)" is the metadata row, and "Parser (found)" is what the code shows.

### Specified (🟢), 21 pages

| Page | Parser (as stated) | Parser (found) |
| :--- | :--- | :--- |
| `binary/o3d.md` | `opts-core` / `opts_core::formats::o3d` | `opts-omsi-binary::formats::o3d` |
| `binary/x.md` | `opts-core` / `opts_core::formats::x` | `opts-omsi-binary::formats::x` |
| `map/chrono.md` (🟢 Implemented) | `opts-core` / `opts_core::formats::chrono` | `opts-omsi-map::formats::chrono` |
| `map/lists.md` | `opts-core` / `opts_core::formats::map::lists` | `opts-omsi-map::formats::map::lists` |
| `text/humans.md` | `opts-core` / `opts_core::formats::humans` | `opts-omsi-text::formats::humans` |
| `text/money.md` | `opts-core` / `opts_core::formats::money` | `opts-omsi-text::formats::money` |
| `text/org.md` | `opts-core` / `opts_core::formats::org` | `opts-omsi-text::formats::org` |
| `text/sco.md` | `opts-core` / `opts_core::formats::sco` | `opts-omsi-scenery::formats::scenery::sco` |
| `text/sli.md` | `opts-core` / `opts_core::formats::sli` | `opts-omsi-scenery::formats::scenery::sli` |
| `text/texture-cfg.md` | `opts-core` / `opts_core::formats::texture_cfg` | **no such module**; see mismatches (`opts-bevy/src/texture/cfg_flags.rs`) |
| `text/vehicles/bus.md` | `opts-core` / `opts_core::formats::bus` | `opts-omsi-vehicles::formats::vehicles::bus` |
| `text/vehicles/const.md` | `opts-core` / `opts_core::formats::constfile` | `opts-omsi-text::formats::constfile` |
| `text/vehicles/hof.md` | `opts-core` / `opts_core::formats::hof` | `opts-omsi-vehicles::formats::vehicles::hof` |
| `text/vehicles/model_cfg.md` | `opts-core` / `opts_core::formats::model_cfg` | `opts-omsi-vehicles::formats::vehicles::model` |
| `text/vehicles/passengercabin_cfg.md` | `opts-core` / `opts_core::formats::passengercabin_cfg` | `opts-omsi-vehicles::formats::vehicles::cabin` |
| `text/vehicles/paths_cfg.md` | `opts-core` / `opts_core::formats::paths_cfg` | `opts-omsi-vehicles::formats::vehicles::paths` |
| `text/vehicles/sound_cfg.md` | `opts-core` / `opts_core::formats::sound_cfg` | `opts-omsi-sound` (module `sound`; no `sound_cfg` name) |
| `text/vehicles/setvars.md` | `opts-core` (`formats::cti`, `formats::varlist`) | `opts-omsi-vehicles::setvars` |
| `text/vehicles/varnamelist.md` | `opts-core` / `opts_core::formats::varnamelist` | `opts-omsi-text::formats::varlist` |
| `text/vehicles/osc.md` | `opts-sim` / `opts_sim::script` (corrected 2026-10-16) | `opts-sim::script` (lexer, compiler, VM) |
| `text/zug.md` | `opts-core` / `opts_core::formats::trains` | `opts-omsi-scenery::formats::trains::zug` |

### Corpus-verified or implemented in part (✅), 1 page

| Page | Parser (as stated) | Parser (found) |
| :--- | :--- | :--- |
| `text/environment.md` | `opts-core` / `formats::envir`, `formats::weather` | `opts-omsi-text::formats::envir`, `opts-omsi-weather` |

The page uses a checkmark in place of a status word. The page-level status is therefore not a standard marker.

### Draft (🟡), 25 pages

| Page | Parser (as stated) | Parser (found) |
| :--- | :--- | :--- |
| `binary/o3d-chunks.md` (companion to `o3d.md`) | `opts-core` | `opts-omsi-binary::formats::o3d::chunks` |
| `community-crosscheck.md` | `opts-core` | n/a (secondary source, summariser-based) |
| `map/global-cfg.md` | `opts-core` / `opts_core::formats::map::global` | `opts-omsi-map::formats::map::global` |
| `map/gtfs.md` | none | none (future exporter, not built) |
| `map/tiles.md` | `opts-core` / `opts_core::formats::map::{tile, terrain, water}` | `opts-omsi-map::formats::map::{tile, terrain, water}` |
| `map/timetables.md` | `opts-core` / `opts_core::formats::map::timetable` | `opts-omsi-timetable` (crate) |
| `text/cfg.md` (hub) | `opts-core` | n/a (index of `.cfg` subsystems) |
| `text/engine-config.md` | `opts-core` / `opts_core::formats::engine_config` | `opts-omsi-text::formats::engine_config` |
| `text/fonts.md` | `opts-core` / `opts_core::formats::oft` | `opts-omsi-text::formats::oft` |
| `text/keyword-indentation.md` (investigation, 2026-10-14) | none | none (scanner judged unchanged) |
| `text/misc-types.md` (covers `.ovh .hum .cti .oft .otp .owt .oop .olf .ocu .zug .amf` and backups) | `opts_core::formats::{ovh, hum, cti, oft, otp, owt, oop, olf, ocu, zug, amf}` | partial; see mismatches |
| `text/opl.md` | `opts-core` / `opts_core::formats::opl` | **no such module** |
| `text/repaints.md` | `opts-core` / `opts_core::formats::repaint` | `opts-repaints` crate (not in `opts-omsi*`) |
| `text/scenery-scripts.md` | `opts-core` / `opts_core::formats::osc::scenery` | **no such module** (`osc` lives in `opts-sim`) |
| `text/sco-sli-audit.md` (addendum) | `opts-core` | addendum; see `sco` and `sli` |
| `text/ticketpacks.md` | `opts-core` / `opts_core::formats::ticketpack` | `opts-omsi-text::formats::ticketpack` |
| `text/timetable.md` | none stated (only module line) | `opts-omsi-timetable`, `opts-omsi-text::formats::timetable` |
| `textures.md` | `opts-core` / `opts_core::formats::texture` | **no such module**; decoding in `opts-bevy/src/texture/` (`dds_image`, `bmp`, `decode`) |
| `wav.md` | `opts-core` / `opts_core::formats::wav` | `opts-wav` crate (re-exported by the `opts-omsi` facade) |
| `text/vehicles/callbacks.md` | none | none (inferred from call sites) |
| `text/vehicles/events.md` (M-0118 research draft) | none | none |
| `text/vehicles/osc-guide.md` | none | none (guide) |
| `text/vehicles/predefined-variables.md` | `opts-core` / `opts_core::formats::osc::predefined` | **no such module** (predefined tables in `opts-sim`) |
| `text/vehicles/script-sets.md` | `opts-core` / `opts_core::formats::osc::set` | **no such module** |
| `text/vehicles/vehicle-corpus-audit.md` (addendum) | `opts-core` / `opts_core::formats::{hof, osc, varnamelist, constfile}` | addendum |

### Stub (🟡 Stub, observation only), 9 pages

| Page | Parser (as stated) | Parser (found) |
| :--- | :--- | :--- |
| `dat.md` | `opts-core` (not yet planned) | none |
| `html.md` | `opts-core` (not yet planned) | none |
| `ipr.md` | `opts-core` (not yet planned) | none |
| `itx.md` | `opts-core` (not yet planned) | none |
| `kennz.md` | `opts-core` (not yet planned) | none |
| `kyb.md` | `opts-core` (not yet planned) | none (`engine_config` reads `keyboard.cfg`, not `.kyb`) |
| `off.md` | `opts-core` (not yet planned) | none |
| `sichtbar.md` (also covers `.unsichtbar`) | `opts-core` (not yet planned) | none |
| `xsli.md` | `opts-core` (not yet planned) | none |

### Non-format pages and index pages, 8 pages

- Non-format drafts, 2: `gap-analysis.md` (coverage gap list), `inventory.md` (install inventory).
- Index or overview pages with no status line, 6: `formats/README.md`, `binary/README.md`, `map/README.md`, `text/README.md`, `overview.md`, `text/report-format.md`.

Totals: 21 🟢, 1 ✅, 25 🟡 draft, 9 🟡 stub, 8 non-format or index. That is 64.

---

## Coverage matrix

Format groups are ordered by install file count (from `inventory.md`). "Spec" is the page that covers the extension. "Status" is that page's marker. "Consumers" lists crates that reference the parser by path (the strict scan above). "Gap" names the mismatch or hole, if any.

| Format (install count) | Spec page | Status | Parser crate / module | Consumer crates (file count) | Gap |
| :--- | :--- | :---: | :--- | :--- | :--- |
| `.o3d` (165,766) | `binary/o3d.md` | 🟢 | `opts-omsi-binary` `o3d` | opts-bevy (15), opts-world-load (2), opts-benchmark (4), opts-game (1), opts-tools (1), opts-omsi-scenery (3) | Metadata says `opts-core`. |
| `.dds` `.bmp` `.tga` `.png` `.jpg` `.jpeg` (approx. 200,000 combined) | `textures.md` | 🟡 | none under `opts-omsi`; decoding in `opts-bevy/src/texture/` | opts-bevy (18), opts-game (9), opts-world-load (2), opts-benchmark (3) | Stated module `opts_core::formats::texture` does not exist. Rendering semantics unverified (Q-TX02, Q-TX04, Q-TX05). |
| `.x` (8,145) | `binary/x.md` | 🟢 | `opts-omsi-binary` `x` | opts-bevy (7), opts-omsi (5), opts-benchmark (1), opts-tools (1) | None beyond metadata. |
| `.sco` (50,499) | `text/sco.md` | 🟢 | `opts-omsi-scenery` `scenery::sco` | opts-bevy, opts-world-load, opts-traffic, opts-benchmark (counts in the scan are path-based and approximate) | Metadata says `opts-core`. |
| `.sli` (12,784) | `text/sli.md` | 🟢 | `opts-omsi-scenery` `scenery::sli` | opts-bevy (4), opts-traffic, opts-world-load (1) | None beyond metadata. |
| `.bus` (1,485) | `text/vehicles/bus.md` | 🟢 | `opts-omsi-vehicles` `vehicles::bus` | opts-bevy (9), opts-game (3), opts-sim (8), opts-world-load (1) | None beyond metadata. |
| `.ovh` (1,061) | `misc-types.md` (no page) | 🟡 | `opts-omsi-vehicles` path (the `.ovh` is read by the `.bus` parser per the spec) | Indirect: `opts-omsi-map` lists, `opts-omsi-scenery` trains, `opts-catalogue` (classification) | No dedicated spec page. The spec says it "should be loaded by the same parser" as `.bus`; not verified in code. |
| `.hof` (27,729) | `text/vehicles/hof.md` | 🟢 | `opts-omsi-vehicles` `vehicles::hof` | opts-bevy (6), opts-game (2), opts-omsi (4) | Metadata says `opts-core`. |
| `.zug` (208) | `text/zug.md` | 🟢 | `opts-omsi-scenery` `trains::zug` | opts-game (13 path-based), opts-world-load (4) | None. (Earlier `misc-types` note is superseded by the zug page.) |
| `.osc` (5,821) | `text/vehicles/osc.md` | 🟢 | `opts-sim::script` (not `opts-omsi`) | opts-sim (5), opts-game (5), opts-bevy (3), opts-world-load (1) | The language runtime is in `opts-sim`, not in a format crate. Spec corrected on 2026-10-16. |
| `.cfg`, global (18,688) | `text/cfg.md` (hub) | 🟡 | per subsystem | per subsystem | Hub, not a format. |
| `model.cfg` (`model_cfg.md`) | `text/vehicles/model_cfg.md` | 🟢 | `opts-omsi-vehicles` `vehicles::model` | opts-bevy (6), opts-world-load (7), opts-sim (1) | Name drift: spec says `model_cfg`. |
| `paths.cfg` (`paths_cfg.md`) | `text/vehicles/paths_cfg.md` | 🟢 | `opts-omsi-vehicles` `vehicles::paths` | opts-traffic (7), opts-world-load (9), opts-bevy (3), opts-game (3) | Name drift. |
| `passengercabin.cfg` | `text/vehicles/passengercabin_cfg.md` | 🟢 | `opts-omsi-vehicles` `vehicles::cabin` | opts-game (2), opts-world-load (1) | Name drift. |
| `sound.cfg` | `text/vehicles/sound_cfg.md` | 🟢 | `opts-omsi-sound` | opts-game (13 path-based), opts-sim (1) | Name drift; code has no `sound_cfg` identifier. |
| `texture.cfg` | `text/texture-cfg.md` | 🟢 | `opts-bevy/src/texture/cfg_flags.rs` (`TextureFlags`: moisture, puddles, surface) | opts-bevy | Parser lives outside the OMSI crates. Only three keywords are read, so 🟢 needs checking against the full page. |
| `engine config` (`keyboard.cfg`, `gamectrler.cfg`) | `text/engine-config.md` | 🟡 | `opts-omsi-text` `engine_config` | opts-bevy (3), opts-game (2), opts-world-load (1) | None. |
| `global.cfg`, `.osn` (`map/global-cfg.md`) | `map/global-cfg.md` | 🟡 | `opts-omsi-map` `global`, `osn` | opts-world-load (7), opts-bevy (3), opts-benchmark (2) | Draft status with a parser already in use. |
| `.map` (13,938) | `map/tiles.md` | 🟡 | `opts-omsi-map` `tile` | opts-world-load (38 path-based), opts-bevy (12), opts-game (5) | Draft with heavy use. Many field meanings unverified (11 open rows). |
| `.terrain` (12,277) | `map/tiles.md` | 🟡 | `opts-omsi-map` `terrain` | opts-bevy (9), opts-world-load (19), opts-game (1) | Same. |
| `.water` (1,485) | `map/tiles.md` | 🟡 | `opts-omsi-map` `water` | opts-world-load (1), opts-bevy (3) | Same. |
| `.prt` (13,344) | `map/tiles.md` | 🟡 | none found by extension literal | none | **Unverified.** The spec lists `.prt` under tiles, but no reader matched. Check the tile loader. |
| `.hole` (147) | `map/tiles.md` | 🟡 | none found by extension literal | none | **Unverified.** Same as `.prt`. |
| `.ttp` `.ttr` `.ttl` (13,202) | `map/timetables.md` | 🟡 | `opts-omsi-timetable` | opts-game (11), opts-world-load (12), opts-bevy (2), opts-traffic (2), opts-traffic-schedule (2) | Draft status, parser in use. |
| `.txt` varlist (`varnamelist.md`) | `text/vehicles/varnamelist.md` | 🟢 | `opts-omsi-text` `varlist` | opts-sim (1), opts-repaints (1) | Name drift. |
| `.txt` const (`const.md`) | `text/vehicles/const.md` | 🟢 | `opts-omsi-text` `constfile` | opts-sim (3), opts-world-load (1) | Name drift. |
| `ailists` / lists (`map/lists.md`) | `map/lists.md` | 🟢 | `opts-omsi-map` `lists`, `opts-omsi-ailist` | opts-game (4), opts-bevy (2), opts-world-load (2), opts-traffic (1) | None. |
| `.chrono` (`map/chrono.md`) | `map/chrono.md` | 🟢 | `opts-omsi-map` `chrono` | opts-world-load (4), opts-game (1), opts-traffic (1) | None. |
| `.wav` (42,375) | `wav.md` | 🟡 | `opts-wav` (facade re-export) | opts-game (1 path-based; opts-game uses sound broadly) | Draft; Q-WAV01 to Q-WAV05 open. |
| `.mp3` (18) | none | none | none | none | **Gap.** Inventory says "referenced like WAV", so OMSI scripts name mp3 files. No spec, no parser. |
| `.html` (1,317) | `html.md` | 🟡 stub | none | none | Stub only. The largest uncovered file type in the install (see below). |
| `.hum` (58) | `misc-types.md` | 🟢 (`humans.md`) | `opts-omsi-text` `humans` | opts-bevy (3), opts-world-load (2), opts-sim-pedestrian (1) | Spec page is `humans.md`, not `misc-types.md`. |
| `.otp` (59) | `misc-types.md` / `ticketpacks.md` | 🟡 | `opts-omsi-text` `ticketpack` | opts-game (2), opts-world-load (2), opts-passenger-spec (1) | Draft. |
| `.owt` (80) | `environment.md` | ✅ | `opts-omsi-weather` | opts-game (13 path-based), opts-bevy (4) | Marker is not standard. |
| `.oft` (1,056) | `text/fonts.md` | 🟡 | `opts-omsi-text` `oft` | opts-bevy (4), opts-omsi-vehicles (5) | Draft. |
| `.cti` | `misc-types.md` | 🟡 | `opts-omsi-text` `cti` | opts-repaints (1), opts-game (1) | Draft. |
| `.org` (385) | `text/org.md` | 🟢 | `opts-omsi-text` `org` | opts-bevy (1), opts-game (1), opts-fleet-number (1) | Metadata says `opts-core`. |
| `.dsc` (935) | `map/global-cfg.md`, `misc-types.md` | 🟡 | none found by extension literal | none | **Unverified.** The name shows up only in tool and scan code. Check whether any reader exists. |
| `.surf` (1,182 in inventory; 1,280 in `misc-types.md`) | `textures.md` | 🟡 | `opts-road-surf` crate (reads `.surf` beside textures) | opts-road-surf (1) | Counts differ between pages. |
| `.rra` (36) | `misc-types.md` | ✅ (in misc-types) | none | none | Spec claims coverage, no reader. |
| `.rdy` (5,590) | `misc-types.md` | 🟡 (in misc-types) | none | none | Spec describes it as a cached `.o3d`-format terrain mesh. No reader; 5,590 files. |
| `.ocu` (9) | `misc-types.md` | 🟡 (in misc-types) | none (0 hits) | none | Spec only. |
| `.amf` (22) | `misc-types.md` | 🟡 (in misc-types) | none (0 hits) | none | Spec only. Spec says not needed at run time. |
| `.oop` (75) | `misc-types.md` | 🟡 (in misc-types) | none; opts-catalogue classifies by extension only | opts-catalogue (reference) | Spec only. |
| `.olf` (42) | `misc-types.md` | 🟡 (in misc-types) | none; opts-catalogue classifies by extension only | opts-catalogue (reference) | Spec only. |
| `.kyb` (2) | `kyb.md` | 🟡 stub | none; opts-catalogue classifies by extension | opts-catalogue (reference) | Stub. |
| `.off` (5) | `off.md` | 🟡 stub | none | none | Stub. |
| `.xsli` (5) | `xsli.md` | 🟡 stub | none | none | Stub. |
| `.itx` (10) | `itx.md` | 🟡 stub | none | none | Stub. |
| `.ipr` (10) | `ipr.md` | 🟡 stub | none | none | Stub. |
| `.kennz` (2) | `kennz.md` | 🟡 stub | none | none | Stub. |
| `.sichtbar` `.unsichtbar` (6) | `sichtbar.md` | 🟡 stub | none | none | Stub. |
| `.dat` (1) | `dat.md` | 🟡 stub | none | none | Stub. |
| `.bu` (1,031) | `misc-types.md` (backups) | mention only | none | none | Backup copies of `.sco`. Not a format; no spec or parser. |
| `.xml` (9) | none | none | `opts-holidays` parses holiday XML | opts-holidays, opts-bevy (calendar) | Parser without spec. Inventory marks it non-OMSI. |
| `.odr` (1) | `community-crosscheck.md` | mention only | none | none | Single sample. |

---

## Mismatches between spec status and code

Each item is a claim that the code does not support or a status that does not match what exists. Nothing has been fixed.

1. **Systemic: `opts-core` metadata.** Almost every page names `opts-core` or `opts_core::formats::*` as the parser. `opts-core` is a facade. The real code is in `opts-omsi` and its satellites, and `opts-core` only re-exports it. This affects roughly 50 pages.
2. **🟢 with a parser module that does not exist:** `text/texture-cfg.md` names `opts_core::formats::texture_cfg`. The only reader is `opts-bevy/src/texture/cfg_flags.rs`, which reads three keywords. Either the 🟢 is too strong for the full page, or the page's implementation section lies outside the stated module.
3. **🟢 with name drift only:** `varnamelist`, `passengercabin_cfg`, `paths_cfg`, `model_cfg`, `sound_cfg`, `const`, `hof` and `bus` have parsers under different module names. These are not missing parsers, but the metadata module names do not resolve.
4. **Metadata claims modules that do not exist:** `misc-types.md` lists `opts_core::formats::{ovh, hum, cti, oft, otp, owt, oop, olf, ocu, zug, amf}`. No `ocu`, `amf`, `oop` or `olf` module exists. `ovh` has no dedicated module, and `.ovh` is handled by the `.bus` path or by list and train code. `zug` does exist.
5. **Draft pages naming non-existent modules:** `textures.md` (`formats::texture`), `opl.md` (`formats::opl`), `scenery-scripts.md` (`formats::osc::scenery`), `predefined-variables.md` (`formats::osc::predefined`), `script-sets.md` (`formats::osc::set`). Code for these is in `opts-sim` or `opts-bevy`, or does not exist.
6. **Parser in use, page still a draft (parser ahead of spec):** `map/tiles.md`, `map/timetables.md`, `map/global-cfg.md`, `wav.md`, `text/engine-config.md`, `text/fonts.md`, `text/ticketpacks.md`, `misc-types.md` (`.otp`, `.oft`, `.cti`). These are the highest-traffic formats, and their draft status understates what the consumers rely on.
7. **Spec-only, but the status says ✅ or 🟡 with no code:** `misc-types.md` entries for `.rdy` (5,590 files), `.rra` (36), `.ocu` (9), `.amf` (22), `.oop` (75) and `.olf` (42) have no parser. `kyb.md` (🟡 stub) and `.kyb` are classified by name in `opts-catalogue` only.
8. **Unverified claims of coverage:** `tiles.md` lists `.prt` and `.hole`, and inventory shows them ✅ or 🆕. No reader matched either extension in code. `global-cfg.md` and the inventory show `.dsc` as covered; no reader matched either. These need a direct check of the tile loader before the rows are trusted.
9. **Inventory and spec counts disagree:** `.surf` is 1,182 in `inventory.md` and 1,280 in `misc-types.md`. `.rpc` is 77 in the inventory and 142 in `misc-types.md`. The inventory is regenerated by P-100; `misc-types.md` is hand-written. One of them is stale.
10. **Inventory coverage column overstates two rows:** `.osc` is ✅ against `osc.md`, whose parser is in `opts-sim` and not in any format crate. `.hum` is ✅ against `misc-types.md`, but the parser has its own page (`humans.md`).
11. **Stub pages say "not yet planned" but some formats have readers in other crates:** none of the nine stubs has a reader anywhere, so their status is consistent. `kyb` has only a catalogue reference, and `engine_config` reads `keyboard.cfg` instead. The stub status is correct, but the `.kyb` ✅ in the inventory is not.

---

## Uncovered file types

Ranked by the number of installed files that have neither a spec page nor a parser, from the inventory. Rows that are marked "n/a — not OMSI data" in the inventory are excluded (Windows, office, archive, source-model and tool files that are not OMSI formats). Counts are the inventory's, and they are from the 2026-10-04 run.

**A. Neither a spec page nor a parser, OMSI-adjacent (mention-only or none):**

| Rank | Extension | Files | Note |
| :--- | :--- | ---: | :--- |
| 1 | `.bu` | 1,031 | Backup copies of `.sco`. Mentioned in `misc-types.md`, no spec, no parser. |
| 2 | `.mp3` | 18 | Referenced like WAV by scripts. **No spec, no parser.** Highest-priority OMSI-referenced gap in this group. |
| 3 | `.rpc` | 77 (142 in misc-types) | Repaint-tool template sets. Mentioned only. |
| 4 | `.sfk` | 35 | Sound Forge peak files, not loaded. Mentioned only. |
| 5 | `.backup`, `.bak`, `.bkp`, `.old`, `.neu`, `.aod`, `.maptest`, `.chronoterrrelevant` | about 150 combined | Editor backups of maps, HOFs, scripts and varlists. Mentioned only. |
| 6 | `.back` | 2 | Backup of an IBIS font bitmap. |
| 7 | `.wavx` | 1 | WAV with an odd extension (variant or disabled copy). |
| 8 | `.odr` | 1 | Driver file, single sample. Mentioned only in `community-crosscheck.md`. |

Non-OMSI editor and tool files with no spec or parser (`.pdn` 687, `.blend` 380, `.psd` 174, `.blend1` 105, `.psp` 22, `.obj` 19, `.xcf` 17, `.mtl` 15, `.tif` 14, `.3ds` 8, `.blend2` 11) are listed for completeness. They are authoring-tool files, and the inventory marks most of them as tool files, not OMSI data.

**B. Spec page exists, parser missing (not "neither", but the largest gaps in the matrix):**

| Extension | Files | Spec | Note |
| :--- | ---: | :--- | :--- |
| `.html` | 1,317 | stub | Largest uncovered runtime-adjacent type. Stub only. |
| `.rdy` | 5,590 | `misc-types.md` | Cached terrain mesh, spec says it is valid `.o3d`. No reader. |
| `.oop` | 75 | `misc-types.md` | Option preset. Not needed for rendering per the spec. |
| `.olf` | 42 | `misc-types.md` | Language string table. Catalogue reference only. |
| `.rra` | 36 | `misc-types.md` | BMP beside textures; purpose unknown. |
| `.amf` | 22 | `misc-types.md` | Add-on manifest. |
| `.ocu` | 9 | `misc-types.md` | Vehicle-use rules. |
| `.itx`, `.ipr`, `.off`, `.xsli`, `.sichtbar`, `.kennz`, `.kyb`, `.dat` | 10, 10, 5, 5, 6, 2, 2, 1 | stubs | Stubs. |

---

## Open questions

- **Open Questions tables.** 53 pages carry an "Open Questions" section. Four of the 54 files that name the phrase have no table (`overview.md`, `binary/o3d-chunks.md`, `text/cfg.md`, `text/humans.md`). Across the 53 tables there are 229 question rows. 41 rows are marked closed (✅ or strikethrough). That leaves about 188 open rows. The count is a row count, not a count of distinct questions, and it treats any unmarked row as open.
- **Highest-priority open items in the parser set:** Q-TX02 and Q-TX04 (texture container and NPOT handling), Q-WAV01 (MPEG inside `.wav`), Q-CC02 (`[matl_alpha]` modes 0 to 3 and 16), and Q-TX07 (UV V-convention, marked 🔴 High).
- **Unresolved by this audit:** whether `.prt`, `.hole` and `.dsc` have a reader at all (see mismatch 8); whether `.ovh` should have its own parser or share `.bus`; whether `.mp3` is read by OMSI at all (the inventory says "referenced like WAV", which is not evidence that OMSI loads it); whether the `.rdy` cache is needed, given the spec's note that OPTS can rebuild it from `.map.terrain`.
- **Not settled:** counts in the matrix for consumer crates come from a path scan and are approximate. A build-time check with the `omsi_uses.py` ratchet would be more exact, but that is out of scope for a docs-only phase.

---

## Terms this report introduces

- **Facade crate** — a crate that re-exports another crate's modules so old paths still resolve. `opts-core` is one (ADR-0014).
- **Spec status marker** — the emoji in a format page's status line: 🟢 Specified, 🟡 Draft or Stub, ✅ for a checkmark used in place of a status word.
- **Stub spec** — a format page written by the P-100 reconnaissance pass from observation alone, with no reader planned yet.
- **Parser (as stated)** — the value in a spec page's "Parser Crate" or "Parser Module" metadata row, before checking it against code.
- **Parser (found)** — where the code actually implements a format, located by listing modules and grepping paths.
- **Catalogue-only recognition** — a format that `opts-catalogue` classifies by file extension but no reader parses.
- **Mention-only** — a file type named in another spec page without a page of its own and without a parser.
- **Consumer crate** — a crate that names a format's parser module through a path in its source.
- **Ratchet** — the `docs/dev/omsi-uses-known.txt` count of engine-crate files that still reach OMSI-shaped types. Its numbers may only fall.
- **Metadata drift** — a difference between a page's stated module name and the real module name, or between its stated crate and the crate that holds the code.
