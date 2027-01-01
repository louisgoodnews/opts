# Open questions in the sco / sli / texture-cfg / scenery-scripts specs (2026-12-31)

Scope: the open questions and unverified statements in `docs/src/formats/text/{sco,sli,sco-sli-audit,texture-cfg,scenery-scripts}.md` and `docs/src/formats/community-crosscheck.md`.
Method: code reading (`crates/opts-omsi-scenery`, `opts-omsi-scan`, `opts-omsi-vehicles` light parser, `opts-bevy`, `opts-world-load`), the existing docs, and a few web searches. No cargo build or test, no code change.
Installed game: **not present** on this machine (the corpus path in the docs, `/home/louisgoodnews/...`, does not exist here). No corpus count could be re-run.
Community wiki `reboot.omsi-webdisk.de`: **did not resolve** in this session (DNS failure from the cloud proxy). Its facts below are second hand, copied from the existing docs.

## Summary table

| Question | Verdict | Next step |
| :--- | :--- | :--- |
| Q-SCO-001 / Q-CC02 / Q-SLI-005: `[matl_alpha]` modes 0, 1, 2, 3, 16 | OPTS: 0 = texture alpha ignored, 2 = blend, others = mask (verified). OMSI behaviour **open** | Game test: one alpha texture under each mode |
| Q-AUD-005: do misspelled collision keywords work in OMSI? | OPTS **drops** most misspellings (verified code gap). OMSI **open** | Game test with `[nocolission]` and a vehicle driven into it |
| Q-AUD-004: `isshadow` / `schadow` | OPTS ignores them (verified). OMSI **open** | Game test: toggle shadow |
| Q-CC01: keyword case sensitivity | OPTS matches case-insensitively (verified). OMSI **open** | Game test with `[NIGHTMAPMODE]` |
| Q-SCO-003: `[LOD]` direction and `[LOD] 0` | Parser stores the number only; no group-end logic (verified). Direction **open** | Render check on one LOD object in game |
| Q-SCO-004: `[light_enh_2]` 23 vs 24 lines | **Settled in code** (verified, matches `sco.md`) | None for OPTS; the 25-parameter wiki claim (Q-CC07) needs a census |
| Q-SCO-006: path indicator value 1 | Field read (verified); value-1 meaning is a doc claim, not re-read | Game turn-signal check |
| Q-SCO-009: `[use_traffic_light]` scope | Setter verified (`sco/traffic.rs:56-61`); clearing after the next path **not re-read** | Read the path arm |
| Q-SLI-001: `[patchwork_chain]` | **No parser** (verified by grep) | Decide: implement, or mark spec unimplemented |
| Q-SLI-002 / Q-SLI-003: `[rail_enh]` first value, `[path_2]` sixth value | Stored under assumed names; nothing interprets them (verified) | Game check |
| Q-SLI-004: `[third_rail]` voltage codes | **No parser** (verified). The "resolved" note is second hand | Tram script read in game; then decide |
| Q-TC01: surface values 9 to 16 | Code reads any integer (verified). Names are wiki-only | Game check on a mud or pavers texture |
| Q-TC02: default surface without a `.cfg` | OPTS default asphalt, 0 (`road_surf_load.rs:39`). An OPTS choice, **not** OMSI proof | Game drive over an uncovered texture |
| Q-TC03: `[terrainmapping]` | **No reader** in `crates/` (verified) | Game: what the flag changes |
| Q-TC04: `[moisture]` vs `[puddles]` | Independent in code (verified). OMSI **open** | Game: puddles-only texture |
| Q-AUD-001/002/003/006: `[matl_allcolor]`, `[mass]`, `[momentofintertia]`, `[tex_detail_factor]`, `[triggerbox_new]`, `[blockpath]`, `[illumination_interior]`, `[viewpoint]`, `[newfont]` | **Not checked** (no grep done in this read) | Grep each keyword in `sco/`, then game test |
| Q-CC04: UTF-16 hof files | Generic decoder reads UTF-16 BOM (verified). hof parser not re-read | Game load of one UTF-16 hof |
| Q-CC05: `.odr` meaning | Single sample; no code reads it (not re-checked) | Game: create a driver, diff the file |
| Q-CC06: 8-slot stack | Out of scope for these pages (script VM) | Corpus measurement (needs install) |

Divergences between docs and code (section B) are the most actionable result: B1 and B2 change what is drawn or collided.

## A. Verified by reading code

### A1. Keyword scanner (shared by sco and sli)

- A keyword line starts at column 0 with `[` and ends with `]`, and is lowercased (`crates/opts-omsi-scan/src/blocks.rs:~47`). OPTS matching is therefore case-insensitive.
- Inside a block only `//` and `#` lines are dropped (`blocks.rs:85`). **Apostrophe-led lines are not dropped**; in a free-form block they become parameters. The audit names apostrophes as a real comment method (`.sco` 38, `.sli` 499 lines). Fixed-index readers (`[path]`, `[light_enh_2]`) and counted-list readers are not affected; only "all lines" readers would be.
- Decoder (`crates/opts-omsi-scan/src/decode.rs`): UTF-16 LE/BE BOM, UTF-8 BOM stripped, UTF-8, then CP1252. Matches the encoding rule in the docs.

### A2. `.sco` keyword handling

- **Collision keywords** (`crates/opts-omsi-scenery/src/formats/scenery/sco/object/properties.rs:61`): only `collision_mesh`, `collisionsmesh`, `collisionmesh`, `collisioionsmesh`.
  - Not accepted: `collsion_mesh` (35 uses per the audit), `collisionsbox` (2).
  - `nocollision` only (`sco/object.rs:18`). **Not accepted**: `nocolission` (172), `nocollsion` (33), `nocollisioion` (14), `nocollission` (8), `no_collision` (6), `noollision` (1). Such lines are ignored and the object keeps its collision. The audit says about 28 % of collision directives use a non-canonical spelling.
  - `friendlyname`, `detail_factor`, `shadow`/`noshadow` match exact spellings only. `friendylname`, `detailfactor`, `nomaplightning`, `suface` are ignored.
  - `isshadow` / `schadow` have no arm, so they are ignored.
- **Modifiers before any `[mesh]`** (doc: "keep in a global slot", T-SCO-005):
  - `[matl]` attaches only if `obj.meshes.last_mut()` exists (`sco/meshes.rs:98-107`). Before a mesh it is **dropped**.
  - `[matl_alpha]` and the other material keywords go to a scratch material when no material exists yet (`sco/meshes.rs:~84-85`). Dropped.
  - `[visible]`, `[mouseevent]`, `[newanim]`, `[shadow]`, `[usetexttexture]` are dropped the same way.
  - Only `[onlyeditor]` (object-wide), `[noshadow]`, `[nocollision]`, `[rendertype]` and the object flags survive at object level.
  - **There is no global slot.** This contradicts `sco.md` §Mesh State Model, §Error Handling and T-SCO-005.
- **`[LOD]`** (`sco/object/properties.rs:38-42`): `st.current_lod = Some(threshold)`. `[LOD] 0` becomes `Some(0.0)`; the parser has no "group end" meaning, although `sco.md` says `0` ends the group. Runtime grouping (`opts-bevy/src/scenery_runtime/spawn/groups.rs:14`) was not re-read.
- **`[matl_alpha]`** is stored as `alpha_mode: Option<u32>` (`meshes.rs:10-12`). Render mapping (`crates/opts-bevy/src/model/o3d_loading/part_builder/materials.rs:60-70`; `crates/opts-bevy/src/material.rs:133-135`):
  - `0` → texture alpha **ignored** (`uses_texture_alpha` is false for 0);
  - `2` → `AlphaMode::Blend`;
  - `1`, `3`, `16` and any other non-zero → `AlphaMode::Mask(0.5)`.
  - This is the OPTS reading behind "OPTS reads `0` as opaque". OMSI's own behaviour is Q-CC02 and needs a game test. The OPTS-251 card records the same change as "implemented, not corpus-verified".
- **`[NightMapMode]`** (`properties.rs:28-31`): parsed into `night_map_mode`, not read in the scenery path. Matches "parsed but not read".
- **`[light_enh_2]`** (`crates/opts-omsi-vehicles/src/formats/scenery/light.rs:94-139`), 0-based: position 0-2, direction 3-5, omni 9, colour 11-13, size 14, inner angle 15, outer angle 16, variable 17, factor 18, cone flag 21, timeconst 22, bitmap 23 (kept only if it has an image extension). Not stored: `up` 6-8, `rotating` 10, z-offset 19. Works for 23 and 24 lines. **Q-SCO-004 is settled in code**; the `sco.md` table matches.
- **`[path]`** (`sco/traffic/geometry.rs:5-35`): needs at least 11 values, else silently **dropped** (`:10-12`). Value 12 is read as `extra`. `[path_2]` shares the arm; values 13-14 are not read.
- **`[use_traffic_light]`** (`sco/traffic.rs:56-61`): sets `st.active_traffic_light`. The clearing rule after the next path was not re-read.
- **Unknown keywords** are skipped silently: `sco/parse.rs` discards the handled flag (`let _handled = ...`). The error table says `WARN`.

### A3. `.sli` keyword handling (`crates/opts-omsi-scenery/src/formats/scenery/sli/parse.rs:53-62`)

- Arms: `length`, `halfcantwidth`, `scaleTexByLength`, `rendertype`, `onlyeditor`, `heightprofile` and its two typos, `texture`, `matl`, `matl_alpha`, `profile`, `profilepnt`, `path`, `path_2`, `rail_enh`. All else → `_ => Ok(())`.
- **Not parsed, silently ignored**: `third_rail`, `terrainholeprofile`, `terrainholeprofilepnt`, `patchwork_chain`, `matl_envmap`, `surface`, `moisture`, `puddles`. A grep for `third_rail`, `terrainhole`, `patchwork`, `volt_rail`, `contactshoe` over all of `crates/` finds nothing. So the structure claims in `sli.md` for these keywords are spec-only, and the "Resolved" third-rail note describes behaviour that has no code.
- `[path]` with fewer than 5 values is **dropped** (`sli/parse/profile.rs:53`), where the doc says pad and warn.
- `[path]` type is any `u32`; type 3 (aircraft) passes through.
- `[path_2]` sixth value → `extra` (`profile.rs:59`), uninterpreted.
- `[rail_enh]` names (`profile.rs:73-79`) are the doc's assumptions, including "rail length" for the first value.
- `[matl_alpha]` in `.sli` → `alpha_mode` (`sli/parse/meta.rs:80-86`), uninterpreted.
- Profile texture index: malformed → texture 0 with a warning (`profile.rs:12-20`), as documented.

### A4. Texture property files (`<texture>.cfg`)

- `TextureFlags::parse` (`crates/opts-bevy/src/texture/cfg_flags.rs:20-37`): arms `[moisture]` (line 29), `[puddles]` (30), `[surface]` (31). Indented lines skipped; case-insensitive. **`[terrainmapping]` has no arm** and nothing in `crates/` names it. The page's Draft status is correct.
- `moisture` and `puddles` are separate booleans (`cfg_flags.rs:9-11`).
- **Second `[surface]` reader**: `crates/opts-world-load/src/road_surf_load.rs:29-40` (`surface_type`). It **trims every line before matching**, so an indented tutorial line `\t[surface]` counts when no real `[surface]` exists. This differs from `TextureFlags::parse`. Whether a real file triggers it needs the corpus.
- No `.cfg` → `surface_type` returns 0 (`road_surf_load.rs:39`). This is an OPTS default only.
- Surface values are read with no range check.

### A5. Scenery scripts

- `[script]`, `[varnamelist]`, `[stringvarnamelist]`, `[constfile]` are read (`crates/opts-world-load/src/scenery_objects/template.rs:12-23`).
- `TrafficLightPhase` is wired to the junction's light program (`crates/opts-world-load/src/scenery_objects/signal.rs:6`; `crates/opts-bevy/src/scenery_runtime/effects.rs:30`). The phase-to-lamp mapping was not re-derived (Q-SC01 open).

## B. Divergences between docs and code (CLAUDE.md §10 defects)

| # | Doc says | Code does | Where |
| :--- | :--- | :--- | :--- |
| B1 | Modifiers before any `[mesh]` go to a global slot (`sco.md` §Mesh State, §Error, T-SCO-005) | Dropped | `sco/meshes.rs:98-107`, `~84-85` |
| B2 | Misspelled collision and no-collision keywords are accepted (`sco.md` §Collision, T-SCO-008; audit aliases) | 4 collision spellings only; no no-collision alias; no `collsion_mesh`, `collisionsbox` | `sco/object/properties.rs:61`, `sco/object.rs:18` |
| B3 | `[LOD] 0` ends the group (`sco.md` §LOD) | Stored as threshold `0.0` | `sco/object/properties.rs:38-42` |
| B4 | Short `[path]` padded with 0 and warned (`sco.md` §Error) | Dropped (fewer than 11) | `sco/traffic/geometry.rs:10-12` |
| B5 | Short `.sli` `[path]` padded and warned (`sli.md` §Error) | Dropped (fewer than 5) | `sli/parse/profile.rs:53` |
| B6 | Unknown keyword: `WARN` (`sco.md`, `sli.md` §Error) | Silent | `sco/parse.rs` (`_handled`); `sli/parse.rs:61` |
| B7 | `[third_rail]`, `[terrainholeprofile]`, `[patchwork_chain]` are part of `.sli` (`sli.md`) | Not parsed | `sli/parse.rs:53-62` |
| B8 | `[third_rail]` handed to the script as `volt_rail` (`sli.md` Resolved note) | No code | none |
| B9 | Comments: indented, apostrophe, `#`/`//` (audit, crosscheck) | Only `//` and `#` dropped in blocks | `opts-omsi-scan/src/blocks.rs:85` |
| B10 | Texture-cfg page describes one reader | Two readers with different rules for indented lines | `cfg_flags.rs:20-37` vs `road_surf_load.rs:29-40` |
| B11 | Q-TC02 default surface | Code default asphalt is an OPTS choice; the doc does not say so | `road_surf_load.rs:39` |

B1 and B2 change what is drawn or collided. B2 means `[nocolission]` objects keep their collision in OPTS today.

## C. Needs the installed game (or a re-run of the corpus census)

1. `[matl_alpha]` 0, 1, 2, 3, 16 (Q-SCO-001, Q-CC02, Q-SLI-005): one alpha texture per mode, rendered in game.
2. Misspelled collision and no-collision keywords (Q-AUD-005, High): a copy with `[nocolission]`, a vehicle driven into it. Decides whether B2 is a bug or faithful.
3. `isshadow` / `schadow` (Q-AUD-004): toggle shadow in game.
4. Keyword case (Q-CC01): `[NIGHTMAPMODE]` in game.
5. `[LOD]` direction and `[LOD] 0` (Q-SCO-003): one LOD object at two distances.
6. `[rendertype] 0` (Q-CC03, 4 uses).
7. `[NightMapMode]` off hours (`scenery-scripts`, `sco.md` ❓): game clock at 2 am and 6 pm.
8. `[matl_allcolor]` (14 values), `[mass]`, `[momentofintertia]` (Q-AUD-001): a test object or vehicle.
9. `[tex_detail_factor]` (Q-AUD-002): distance check.
10. `[triggerbox_new]` parameter list (Q-AUD-003).
11. `[blockpath]`, `[illumination_interior]`, `[viewpoint]`, `[newfont]` (Q-AUD-006).
12. `[traffic_light_stop]`, `[traffic_light_jump]` (Q-SCO-005): junction behaviour and flag meaning.
13. `use_traffic_light` beyond the next path (Q-SCO-009): confirm the clearing in code, then one game check.
14. Path indicator value 1 (Q-SCO-006): turn signal in game.
15. `[crashmode_pole]` (Q-SCO-008): pole break in game.
16. `[path_2]` values 13-14 and the `.sli` `[path_2]` sixth value (Q-SCO-007, Q-SLI-003).
17. `[rail_enh]` first value (Q-SLI-002): rail joints in game.
18. `[third_rail]` contact-shoe codes (Q-SLI-004): needs a tram in game and its scripts; the doc note is second hand.
19. Surface values 9 to 16 (Q-TC01): drive over mud, sand, pavers.
20. Default surface without a `.cfg` (Q-TC02): drive over an uncovered texture.
21. `[terrainmapping]` (Q-TC03): terrain texturing in game.
22. `[moisture]` vs `[puddles]` (Q-TC04): puddles-only texture in game.
23. UTF-16 hof files (Q-CC04, 2,540 files): one load in game.
24. `.odr` fields (Q-CC05): create a driver in game and diff.
25. `[light_enh_2]` 25th parameter and the two-variable layout (Q-CC07): census of installed files.
26. Every corpus count in `sco-sli-audit.md`, `texture-cfg.md`, `scenery-scripts.md`, `community-crosscheck.md` (50,499 `.sco`, 13,363 `.sli`, 12,000 `.cfg`, and so on): re-run on the install.
27. 8-slot stack (Q-CC06): longest expression in the corpus.

## D. Second-hand community facts (not re-checked this session)

The wiki (`reboot.omsi-webdisk.de`, CC BY-SA 4.0) was unreachable. Every 📚 fact in the five pages stays as the M-0006 summariser left it. Check these once the host is allowed: `[matl_alpha]` modes 0-2 and `[rendertype]` (`8-objekt`); collision methods (`59-kollision`); `[light_enh_2]` 25 parameters (`17-licht`); surface types 0-16 (`7-oberflaechenstrukturen`); keyword case and comments (`62-konfigurationsdatei`); hof ANSI rule (`14-hofdatei`). The `[third_rail]` contact-shoe variables come from the tram SDK, not the wiki.

## E. Novel solutions (owner requirement, 2026-12-31)

Searches run: WebSearch "OMSI 2 .sco scenery object file format parser open source" and WebSearch "game asset keyword alias census corpus-driven parser compatibility test without game install" (2026-12-31). Results are listed per idea. Nothing below is claimed as never done before; the results say "no prior work found" where the search found none.

**N1. Alias ratchet built from the corpus census.** What is new: instead of a hand-written alias list, the census of every keyword spelling in the install produces a machine-readable table (canonical → spellings, counts). A test fails whenever a new non-canonical spelling appears that has no decision (accept or ignore) recorded in that table. How it works: the census script writes the table; `opts-omsi-scenery` tests load it and compare with the arms in `properties.rs`. Searched: the two searches above. Nearest found: a Unity asset builder that warns and suffixes on alias collisions (<https://docs.rs/unity-assetdb/0.2.0/src/unity_assetdb/bake.rs.html>), and a Python serialiser's keyword-alias tests (<https://sources.debian.org/src/python-serializable/0.4.1%2Bds-2/tests/test_keyword_aliases.py>). Neither works on a game's keyword corpus. Risk: accepting an alias OMSI ignores, which changes drawn or collided objects. Smallest experiment: the B2 test case in C2, one `.sco` copy per spelling, one vehicle run each. Status: no prior work found for the corpus-driven ratchet itself.

**N2. Differential render probe with the existing harness.** What is new: render the same object in OPTS and in the game from the same camera and compare pixel hashes per alpha mode, which decides Q-CC02 without reading game code. How it works: the scenery harness (`docs/dev/progress/scenery-harness.md`) already renders objects; add a fixed camera and a mode-by-mode table. Searched: the same two searches. Nearest found: O3DParse, a .NET reader and writer for OMSI SCO/O3D/CFG files (<https://packages.nuget.org/packages/O3DParse>), which parses but does not render, and openOMSI, a from-scratch reimplementation aiming to load scenery objects (<https://github.com/turbo-devv/openOMSI/wiki>). Its licence and code were not read and must not be copied. Risk: game screenshot sets differ in exposure and lighting, so the comparison must be relative. Smallest experiment: one object, five alpha modes, one game screenshot per mode. Status: no prior work found for this pairing.

**N3. Acceptance oracle from the game's own logs.** Idea: run OMSI in its debug mode (the `-debug` launch parameter named in the wiki's debug page, per the crosscheck register) and read which objects and keywords it reports as failed. This would answer "does OMSI ignore it" without a driving test. Searched: the two searches; no result. Risk: the debug log may not name keywords at all; the wiki's debug page says nothing about `logfile.txt` (crosscheck register, row 27). Smallest experiment: start the game with `-debug` on one object with a deliberately misspelled keyword and see whether anything is written. Status: open; no prior work found.

## F. Next steps (ordered)

1. Decide B1 and B2 with the owner. B2 is a code change; its test must fail before the fix (a `[nocolission]` line must give `no_collision`). Do not change behaviour before the game test in C2 unless the owner accepts the risk.
2. Mark `third_rail`, `terrainholeprofile`, `patchwork_chain` in `sli.md` as "not parsed", or open an implementation item.
3. Do not add a `[terrainmapping]` reader until its spec is narrower (`texture-cfg.md` already says so).
4. Run the corpus census on a machine with the install (section C26) and the game tests in section C.
5. Ask the owner to allow `reboot.omsi-webdisk.de` in the session network; then check section D.

## Clean room

No OMSI binary, script or asset was opened. Code and docs only. No external text was copied; the search results are cited by link only. The wiki was not reached.
