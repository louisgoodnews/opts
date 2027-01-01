# OPTS-100: the texture fallback chain OMSI and OPTS use

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-100 |
| **Date** | 2026-11-29 |
| **Install** | `OMSI 2` install, read-only: names, extensions and counts only; no file content read or copied (ADR-0002) |
| **Scripts** | `/home/louisgoodnews/nvme2n1/Dokumente/opts-scratch/work/iss100/chain.py` (replay of the code order), `chain_objonly.py` (sensitivity run); reference list from `…/work/iss101/refs.pkl` |
| **Decision** | Option (c): the evidence is insufficient to say which chain OMSI runs. The spec keeps the T204 rule as the only recorded OMSI rule and labels OPTS's wider chain as an OPTS choice. |
| **Status** | Q-R03 stays open. The runtime test in OPTS-100 step 1 has not been run. |

## 1. The code path

Source: `crates/opts-bevy/src/model/texture_load.rs`.

| Step | Line | What it does |
| :--- | ---: | :--- |
| Entry | 132 | `ContentLoader::texture(name, dirs)`; empty names and names of dashes return `None` (no error). |
| Search folders | 64–70 | `search_dirs`: under snow, the `WinterSnowfall`/`WinterSnow` variants; then the given `dirs`; then the global `Texture/`; then the install root. Dry cover (the snow cover is off) adds no variants. |
| Candidate order | 78–82 | The exact name, then `<stem>.dds`, `.bmp`, `.tga`, `.png`, `.jpg`. |
| Loop | 83–88 | Candidates are the outer loop and folders the inner one: every folder is tried for `name`, then every folder for `stem.dds`, and so on. |
| Name search | 90–93 | If no candidate hits, `install.find_by_name(name, near, alt_extensions = true)` (the catalogue lookup, `crates/opts-catalogue/src/lookup.rs:74`). The search is for a same-named file anywhere in the install, relative to the first folder. It is not limited to the `Texture` folders. |
| Nothing found | 143–153 | Names starting with `\` or `Textfeld` are runtime text and are skipped without a log line. Any other name is logged as an error, `texture not found: <name> (searched N folders)`, and the material gets no texture. There is no fallback image. |

Other readers, which use different lists:

| Reader | Line | Difference |
| :--- | ---: | :--- |
| `crates/opts-catalogue/src/extract/refs.rs` (`texture_candidates`) | 25–41 | Same five extensions, but the folder is the outer loop (`texture/`, object folder, `Texture/`) and the extension the inner one. It has no name search. |
| `crates/opts-world-load/src/road_surf_load.rs` (`beside_names`) | 15–19 | Same set in a different order (`dds, bmp, tga, jpg, png`), for the `.surf` companion only. |
| Scenery `[matl]` folders | `crates/opts-world-load/src/tile/finish.rs:92` | `tex_dirs` = the object's `texture/` and the map's `texture/`. The pack's `texture/` is not searched. |
| `[matl_bumpmap]` | `crates/opts-omsi-vehicles/src/formats/vehicles/model/parse/material.rs:62-69` | Parsed into `BumpMap` and never loaded, so the texture chain does not run for bump maps (OPTS-101 section 1). |

## 2. Counts: which candidate resolves each reference

`chain.py` replays the order above over the install. It does not use the real folder list (the map folder is missing) or the real catalogue lookup (the name search is approximated as "same basename anywhere, or same stem with another image extension anywhere"). The sensitivity run below shows how much that matters.

**Scenery `[matl]` (29,961 references in `.sco` files).** 116 runtime-text names are unresolved and skipped as the code does. 29,845 are attempted.

| First hit | Count | Share | Spec status |
| :--- | ---: | ---: | :--- |
| Exact name | 27,082 | 90.7 % | listed (exact file name) |
| `.bmp` requested, `.dds` found | 289 | 1.0 % | listed (T204) |
| `.tga` requested, `.dds` found | 330 | 1.1 % | not listed |
| `.png` requested, `.dds` found | 294 | 1.0 % | not listed |
| `.jpg` requested, `.dds` found | 112 | 0.4 % | not listed |
| Other extension swaps (`psd`, `jpeg`, `bmp`→`png`, `tga`→`png`/`jpg`, `dds`→`bmp`/`png`, `jpg`→`bmp`, `png`→`jpg`) | 16 | 0.1 % | not listed |
| Name search (no candidate, a same-named file elsewhere) | 1,262 | 4.2 % | not listed |
| Unresolved (error logged) | 460 | 1.5 % | n/a |

Totals: 27,371 (91.7 %) resolve through rules the spec lists. 2,014 (6.7 %) resolve only through an extension the spec does not list (752 swaps) or through the name search (1,262). Of the 752 swaps, 736 are `.tga`, `.png` or `.jpg` requests answered by a `.dds`, and 16 are other swaps (including 3 `.psd` to `.dds`).

Sensitivity: with only the object's `texture/` folder (the pack `texture/` removed, the map folder not modelled), exact hits fall to 26,961 and name-search hits rise to 1,386. The extension-swap counts do not change. The name-search count depends on the folder scope and is the least certain figure here.

**`[matl_bumpmap]` (10,553 references in vehicle `model/` configs).** For information only, because OPTS does not load bump maps.

| First hit | Count |
| :--- | ---: |
| Exact name in the vehicle's `Texture/` folder | 4,477 |
| `.bmp` requested, `.dds` found | 135 |
| Other swaps (`.tga` to `.dds`) | 12 |
| Name search | 5,829 |
| Unresolved | 100 |

The bump-map total in this replay (10,553) is not the 9,574 that OPTS-101 reported, and the resolved count (4,612 by listed rules) is not its 3,507. I did not reconcile the two. This is an open discrepancy in the OPTS-101 figures, not a finding about the chain.

**Spec `textures.md` line 52 (the 888).** That paragraph is a sample count, tagged `[S]` in line 44 (1,500 scenery meshes, 4,864 names). The full-corpus replay gives 1,029 `.dds` substitutions across the scenery `[matl]` names. The two figures are different samples, not two readings of one rule.

## 3. What OMSI's log shows

`logfile.txt` at the install root (one session; read for lines that mention a texture). 103 lines mention a texture. Two kinds of line report a missing texture:

| Line kind | Lines | By requested extension |
| :--- | ---: | :--- |
| `Warning: Did not find texture file "<name>"!` | 78 | `.bmp` 54, `.jpg` 19, `.png` 2, `.tga` 1, `.dds` 1, one name with a `.001` ending |
| `File <sco>: texture filename <name> not found in mesh file <mesh>` | 23 | `.bmp` 10, `.png` 11, `.tga` 1, `.dds` 1 |

Findings:

1. OMSI requests names with `.jpg`, `.png` and `.tga` extensions. 22 of the 78 "did not find" lines and 12 of the 23 mesh lines name such a file. So the materials do name these extensions, and OMSI reports them as missing when they are not on disk.
2. The log records only the final miss. It does not show whether OMSI tried another extension first, so it cannot show OMSI's alternates directly.
3. A same-stem test, which checks whether a missing request had a file of another extension anywhere in the install (an upper bound on what OMSI could have found):
   - `.jpg` (19 misses): none had a same-stem file of any other extension. The log cannot test a `.jpg` fallback.
   - `.png` (2 misses): both had a same-stem `.dds` (and `.jpg`) somewhere. OMSI still reported them missing. This agrees with the spec (no `.png` to `.dds` fallback), but only if the `.dds` was outside the folders OMSI searched.
   - `.tga` (1 miss): a same-stem `.dds`, `.bmp`, `.png` and `.jpg` existed somewhere. OMSI still reported it missing. Same caveat.
   - `.bmp` (54 misses): 42 had a same-stem `.dds` somewhere in the install, which is the file T204 says OMSI falls back to silently. 12 had none. The 42 are not proof against T204, because the log has no folder for each request. They are also not proof for it.

## 4. Decision: option (c)

The evidence does not settle the chain.

- Option (a) (the spec is right for OMSI, and OPTS's wider chain is only an OPTS choice) needs evidence that OMSI does not try `.tga`, `.png` or `.jpg` alternates. The log shows the misses but not the attempts, so that evidence is missing. The 42 `.bmp` misses with a `.dds` present somewhere also cut against the T204 rule, unless the folders differ.
- Option (b) (change the code to match OMSI) needs a confirmed OMSI rule. None is confirmed here, so this is not yet a change to make. It would also be a code change, which this review does not make.
- Option (c) (the evidence is insufficient) is the decision. The spec keeps T204 as the recorded OMSI rule and names it as not re-tested. It labels OPTS's chain as a superset that is an OPTS choice.

What a runtime test would show (OPTS-100 step 1, not run here): a fixture folder with a `.tga` (and a separate `.jpg`) request and a same-stem `.dds` in the object's `texture/` folder, plus a control `.bmp` with the same arrangement. If OMSI draws the `.dds` for the `.tga` and `.jpg` requests, the spec's rule is wrong and OPTS's chain matches OMSI for those. If it logs "Did not find" for them, the spec's rule holds and the OPTS chain is wider than OMSI's. The control shows whether the test can detect a silent fallback at all. The fixture must be OPTS's own files (ADR-0002).

## 5. What the spec now says

`docs/src/formats/textures.md` (lines 52–55): line 52 says the 888 are a sample count, not a load rule. The fallback list gets two labelled lines: one for OMSI (T204, not re-tested, with the log check) and one for OPTS (the wider chain, an OPTS choice, not verified as OMSI behaviour).

`docs/src/formats/map/tiles.md` and `docs/src/formats/text/texture-cfg.md` state no fallback chain, so they are unchanged.

## 6. Open

- Q-R03 (report 04) stays open. The remaining case is: does OMSI try `.tga`, `.png` or `.jpg` alternates before logging a miss? The runtime test in section 4 answers it.
- The 42 `.bmp` misses with a same-stem `.dds` elsewhere in the install need the folder of each request. Only a runtime test or a per-request log with a folder would settle them.
- The OPTS-101 bump-map totals (9,574 references, 3,507 resolved) do not match this replay (10,553, 4,612 listed-rule resolutions). Reconcile before quoting either.
- The bump-map chain is not exercised by OPTS at all. Any fallback decision for bump maps waits on Q-R02 in OPTS-101.
