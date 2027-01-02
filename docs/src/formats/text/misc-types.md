# Miscellaneous Extension Types — `.ovh`, `.hum`, `.cti`, `.oft`, `.otp`, `.owt`, `.oop`, `.olf`, `.ocu`, `.zug`, `.amf`, backups and tool files

| Metadata | Value |
| :--- | :--- |
| **Format Family** | Text (keyword-based), a few plain lists |
| **File Extensions** | `.ovh` `.hum` `.cti` `.oft` `.otp` `.owt` `.oop` `.olf` `.ocu` `.zug` `.amf` `.rdy` `.aod` `.bu` `.rra` … |
| **Parser Crate** | `opts-omsi-vehicles` (`.ovh`, through the `.bus` parser), `opts-omsi-text`, `opts-omsi-weather`, `opts-omsi-scenery`, `opts-omsi-oop` (`.oop`, OPTS-114), `opts-omsi-olf` (`.olf`, OPTS-115), `opts-omsi-ocu` (`.ocu`, OPTS-112), `opts-omsi-rra` (`.rra`, OPTS-111), `opts-omsi-amf` (`.amf`, OPTS-113), `opts-omsi-rdy` (`.rdy`, OPTS-110) |
| **Parser Module** | `opts_omsi_text::formats::{cti, oft, ticketpack, humans}`, `opts_omsi_weather` (`.owt`), `opts_omsi_scenery::formats::trains::zug`, `opts_omsi_oop::parse` (`.oop`), `opts_omsi_olf::parse` (`.olf`), `opts_omsi_ocu::parse` (`.ocu`), `opts_omsi_rra::parse` (`.rra`), `opts_omsi_amf::parse` (`.amf`), `opts_omsi_rdy::parse` (`.rdy`); `.ovh`: no module of its own; read by `opts_omsi_vehicles::formats::vehicles::bus::BusManifest::parse_bytes` (`crates/opts-omsi-vehicles/src/formats/vehicles/bus/parse.rs:79`) when `opts-world-load` loads it (`crates/opts-world-load/src/rail/spec.rs:50`, filtered by `crates/opts-world-load/src/rail/ai/variants.rs:40`) |
| **Encoding** | CP1252 mostly; UTF-8, UTF-8+BOM and UTF-16LE occur — detect per file |
| **Status** | 🟡 Draft — structure corpus-verified (`.rra` 2026-11-29: three families, reader in `opts-omsi-rra`); value meanings partly unverified |
| **Last Updated** | 2026-12-25 |

---

## 📖 Overview

This page covers the extension-based types found in the install that have no page of their own. They are small and mostly follow the keyword grammar of [`.sco`](sco.md) (`[keyword]` on its own line, parameters one per line; indented lines are comments). Many carry an **embedded tutorial** written by the OMSI authors, from which parameter names below are taken where quoted.

| Type | Files | Role | Section |
| :--- | ---: | :--- | :--- |
| `.ovh` | 1,061 | Co-equal vehicle definition for AI / rail / air / non-player vehicles (same grammar as [`.bus`](vehicles/bus.md)) | [.ovh](#ovh) |
| `.hum` | 61 (2026-11-29; 58 earlier ❓) | Pedestrian / driver definition | [.hum](#hum) |
| `.cti` | 3,361 (2026-11-29; 3,152 earlier ❓) | Texture-change items (liveries, ads, destinations) | [.cti](#cti) |
| `.oft` | 1,056 | Bitmap font | [.oft](#oft) |
| `.otp` | 67 (2026-11-29; 59 earlier ❓) | Ticket pack | [.otp](#otp) |
| `.owt` | 80 | Weather preset | [.owt](#owt) |
| `.oop` | 75 | Option preset | [.oop](#oop) |
| `.olf` | 42 | Language string table | [.olf](#olf) |
| `.ocu` | 9 | Vehicle-use rules per line | [.ocu](#ocu) |
| `.zug` | 268 (2026-11-29; 208 earlier ❓) | Train consist | [.zug](#zug) |
| `.amf` | 43 (2026-11-27 inventory; 22 earlier ❓) | Add-on manifest | [.amf](#amf) |
| `.rdy` | 8,198 (2026-11-29; 5,590 earlier ❓) | **Terrain mesh in `.o3d` format** (cache) | [.rdy](#rdy) |
| `.aod`, `.bu`, `.org` backup copies | 24 / 1,031 / 1 | Backups of tiles / `.sco` / `.ttl` | [backups](#backup-copies) |
| `.rra` | 74 [C] (2026-11-29; 36 earlier ❓) | Three families: BMP, keyword text, OLE2 | [images](#image-and-authoring-files) |
| `.surf` | 1,631 (2026-11-29, whole install; 1,280 on 2026-10-04) | BMP images beside textures | [images](#image-and-authoring-files) |
| `.pdn`, `.sfk`, `.rpc`, `.blend`, … | | Authoring-tool files | [images](#image-and-authoring-files) |

Evidence tags: **[C]** counted over the whole corpus, **[H]** seen in files, ❓ unverified. No mutation tests in OMSI have been run.

---

## 🔤 General Structure

Shared rules: keyword line = `^\[name\]$` (case-insensitive); everything else is a comment unless it is a parameter line directly after a keyword; `CRLF`; encoding by BOM (`FF FE` = UTF-16LE) else UTF-8 else CP1252.

---

## 📚 Field Reference

### `.ovh`

An `.ovh` ("other vehicle") is a co-equal vehicle definition file alongside [`.bus`](vehicles/bus.md), used for non-player vehicles: AI road traffic, rail vehicles (trains, trams, subways), aircraft, trailers, and parked vehicles. In OMSI, `.ovh` files never appear in the player vehicle selection UI (`is_playable = false`), but are referenced extensively by map AI lists (`ailists.cfg`, 1,004 references) and train consists (`.zug`, 1,166 references, 100% of consist entries). It shares the identical keyword grammar and parser as `.bus`. Census over 1,061 files [C] (1,052 in `Vehicles/`, 9 static scenery objects):

The `[type]` keyword acts as the top-level vehicle simulation domain selector:
- `[type]` omitted: Road vehicle (steered road physics; buses, cars, trucks)
- `[type] 2`: Rail / track vehicle (constrained to rail splines, bogies, train consists; trains, subways, trams)
- `[type] 3`: Aircraft / ambient airborne (3D trajectory without ground friction; airplanes, helicopters, birds)

Census over 1,061 files [C] (count of files, typical parameter lines):

| Keyword | Files | Lines | Keyword | Files | Lines |
| :--- | ---: | :--- | :--- | ---: | :--- |
| `[model]` | 1,054 | 1 | `[newachse]` | 1,061 | 16–22 |
| `[mass]` | 1,054 | 1 | `[momentofintertia]` | 1,053 | 3–4 |
| `[rollwiderstand]` | 1,053 | 1–2 | `[rot_pnt_long]` | 1,040 | 3 |
| `[inv_min_turnradius]` | 1,040 | 6 | `[script]` | 1,052 | 1 + N |
| `[varnamelist]` | 1,049 | 1 + N | `[constfile]` | 1,043 | 1 + N |
| `[sound]` | 959 | 1 | `[set_camera_outside_center]` | 957 | 7 |
| `[set_camera_std]` | 939 | 2 | `[add_camera_driver]` | 934 | 7–8 |
| `[registration_free]` | 729 | 0–5 | `[type]` | 645 | 1 |
| `[coupling_front]`, `[coupling_back]` | 632 | 3 | `[boogies]` | 623 | 1–14 |
| `[boundingbox]` | 468 | 6–7 | `[fixed]` | 476 | 0–10 |
| `[contact_shoe]` | 158 | 6–10 | `[rail_body_osc]` | 263 | 11–20 |
| `[number]` | 215 | 1 | `[registration_automatic]` | 203 | 0–4 |
| `[paths]` | 190 | 1 | `[passengercabin]` | 190 | 1 |
| `[ai_brakeperformance]` | 128 | 8 | `[ai_deltaheight]` | 120 | 1–6 |
| `[ai_veh_type]` | 30 | 1–4 | `[sound_ai]` | 35 | 1 |

Keywords such as `[model]`, `[sound]`, `[paths]`, `[passengercabin]`, `[varnamelist]`, `[script]`, `[constfile]` point to files documented in [`model_cfg`](vehicles/model_cfg.md), [`sound_cfg`](vehicles/sound_cfg.md), [`paths_cfg`](vehicles/paths_cfg.md), [`passengercabin_cfg`](vehicles/passengercabin_cfg.md), [`varnamelist`](vehicles/varnamelist.md), [`osc`](vehicles/osc.md), [`const`](vehicles/const.md). `[number]` and `[registration_list]` name [`.org`](org.md) files. `[ai_veh_type]`/`[ai_*]` are AI-only. Per-keyword semantics follow [`bus.md`](vehicles/bus.md); `bus.md` does not mention `.ovh` itself, so an `.ovh` should be loaded by the same parser.

### `.hum`

Human definition (61 files on 2026-11-29, `Humans/…`; 58 earlier ❓).

| Keyword | Lines | Meaning |
| :--- | ---: | :--- |
| `[model]` | 1 | Model `.cfg` (`model\man01.cfg`). |
| `[seatheight]` | 1 | Seat height in metres (`0.75`). |
| `[humangeom]` | 2 | `<feetdist (FD)>`, `<height>` (`0.2`, `1.75`). |
| `[links]` | 22 or 28 | Joint positions of the right half of the body in the order given by the tutorial: hip (x,y,z), knee (x,y,z), waist (y,z), shoulder (x,y,z), elbow (x,y,z), neck (y,z), hand/carpus (x,y,z), finger (x,y,z, …). 36 files use 28 values, 22 use 22 (older, shorter). |
| `[walk_param]` | 5 (6) | `schrittweite` (step length, default 1.4), `upper_arm_beta` (default 66), `armschwing` (1.0), `walk_huefte` (1.0), `anim_walk_taille` (0.0); some files add a sixth. |
| `[voice]` | 1–7 | Voice id (`M2`) and optionally extra ids. |
| `[mass]` | 1 | Mass in tonnes (`0.07`). |
| `[age]` | 1 | Age in years (10 files). |

### `.cti`

"Texturchange items": OMSI scans a chosen folder for every `*.cti` and merges all `[item]` commands (the file's own text). Used by vehicles and humans for liveries, adverts and destination boards. [C]

| Keyword | Lines | Uses | Meaning |
| :--- | ---: | ---: | :--- |
| `[item]` | 3 | 22,519 | `<item name>` (`HVL`, `Variante1`), `<[CTCTexture] name>` (`farbschema_tex1`), `<texture file>` (`EN92_1_HVL.dds`). Several `[item]` blocks with the same item name form one livery. |
| `[setvar]` | 2 | 58,602 | `<script variable>`, `<value>` (`vis_wimpel_invisible`, `1`): sets a variable when the item is selected. |
| `[visible]` | 2 | 73 | `<variable>`, `<value>`: show/hide flag. |

`[CTCTexture]` names refer to the `[CTC]` / `[CTCTexture]` blocks in `.sco` / vehicle files ([sco.md](sco.md#-text-textures)).

### `.oft`

Bitmap font: `[newfont]` then a list of `[char]` entries.

| Keyword | Lines | Uses | Meaning |
| :--- | ---: | ---: | :--- |
| `[newfont]` | 5 | 1,128 | `<name>` (`DIN Narrow`), `<bitmap>`, `<alpha bitmap>`, `<line height in pixels incl. spacing>` (`56`), `<horizontal gap>` (`4`). |
| `[char]` | 4 | 85,034 | `<character>`, `<x front>`, `<x back incl. gap>`, `<y top>`. |

Used by `[newfont]` in `.sco` and by text textures. [C]

### `.otp`

Ticket pack (67 files on 2026-11-29; 59 earlier ❓). Text describing ticket types and passenger buying behaviour; the tutorial is in German.

| Keyword | Lines | Uses | Meaning |
| :--- | ---: | ---: | :--- |
| `[ticketpack]` | 4 | 59 | `stamper_prop` (probability of stamping on boarding), `ticketbuy_prop` (probability of buying), `chattiness`, `whinge_prop` — all 0–1 (`0.3 0.2 0.4 0.2`). |
| `[ticket]` | 7 | 30 | `name`, `name_english`, `max_stations` (0 = unlimited), `age_min`, `age_max`, `value` (price), `displaystring` (ticket printer text). |
| `[ticket_2]` | 9 (+`dayticket`, `propability`) | 671 | As `[ticket]` plus `dayticket` (day-ticket behaviour: the later in the day, the more rarely it is bought) and `propability` (probability; for day tickets the value up to 09:00). |
| `[voicepath]` | 1 | 32 | Folder with voice/sound files. |

### `.owt`

Weather preset (84 files in the install: 9 in `Weather/`, the rest the scenarios' and maps' `laststn.osn.owt`). Full table with the evidence and what OPTS does with each field: [environment, weather presets](environment.md#weather-presets--weather) and [Weather](../../architecture/weather.md). Corrected readings: `[wind]` is *direction* then *speed* (not speed, direction), `[temp]` is temperature then dew point, `[fog]` is visibility in metres then fog-layer thickness, `[precip]` starts with the type (0 none, 1 rain, 2 snow) followed by an intensity of 0 … 255.

### `.oop`

Option preset (75 files, `option_presets/…`). **Status 🟡 draft** (checked 2026-12-31). Reader: `opts-omsi-oop`, `opts_omsi_oop::parse(&[u8]) -> Result<OopFile, OopError>` (OPTS-114, commit `d66abe69`; all 75 installed files parse without error). No crate other than the reader imports it (grep, 2026-12-31): the game does not use it; it is a tooling reader (decision 0095, OPTS-104 Q2). `opts-catalogue` classifies `.oop` by extension only (`crates/opts-catalogue/src/extract/refs.rs:15`); that is a catalogue entry, not a reader. Structure evidence [C], counted 2026-11-29 by script, no content kept:

- **Encoding:** 75/75 without BOM; CRLF line ends in 75/75; 74 pure ASCII, 1 with one non-ASCII byte that decodes as CP1252 (not UTF-8). 69 end in CRLF, 6 have no final line break.
- **Size:** 1,243 / 1,578 / 1,773 bytes (min / median / max); 127–169 lines per file.
- **Header:** the first 8 bytes are identical in 75/75 files (a banner comment line, `20 47 45 4E 45 52 41 4C`).
- **Blocks:** 3,408 keyword blocks (37–53 per file); 68 distinct keywords; no keyword occurs twice in one file. The reader does not enforce this: it accepts a repeated keyword, and its lookup returns the first block of that name.
- **Values per block:** 0 = 902, 1 = 2,061, 2 = 295 (`[texture]`, `[texfilter]` (70 files), `[performance_dyn_redrefl]`, `[performance_dyn_tile_red]`), 4 = 75 (`[smokesystems]`), 9 = 75 (`[AIMaxCountRandom]`). The earlier "0–1 values" was wrong: a block holds 0 to 9 value lines.
- **Value lines:** 3,626 in total: integer 2,305, decimal 675, text 444, path-like (`\` or `/`) 198, other 4. No tab-separated value; no value starts with `#` or `//`.
- **Comments:** 515 lines that start with a space or a tab; they are not values. The reader treats a tab-led line as a comment too, as it does a space-led one.

The reader types each value by its shape (`OopValue::Integer`, `Decimal`, `Text`) and keeps the keyword names in lower case with their line number. **Meaning of the keywords and values is ❓ unverified**; name them by key, not by a guessed field. Keyword names, as seen in the earlier reading of the spec (meanings ❓; the list is not complete and was not re-checked against the install):

`[last_map]`, `[last_driver]`, `[currWeather_ICAO]`, `[driverview_smooth]`, `[driverview_moving]`, `[no_collision_terrain]`, `[ticketselling]`, `[see_own_driver]`, `[language]`, `[performance_realreflexions]`, `[performance_reflTexSize]`, `[no_stencilbuffer]`, `[no_humans_on_rain_refl]`, `[shadow_stencil]`, `[performance_tiledistmax]`, `[performance_maxObjDist]`, `[performance_minObjSize]`, `[performance_minObjSizeRefl]`, `[maxcomplexity]`, `[maxcomplexity_map]`, `[performance_dyn_redrefl]`, `[performance_dyn_tile_red]`, `[maxFPS]`, `[texture]`, `[texture_uselow]`, `[texmemlimit]`, `[texfilter]`, `[smokesystems]`, `[sound_maxcount]`, `[sound_vol_master]`, `[sound_stereo]`, `[sound_doppler]`, `[gamectrleron]`, `[AIMaxCountRandom]`, `[AIMaxCountParked]`, `[AIPassFactor]`, `[AIMaxCountScheduled]`, `[AIPriorityScheduled]`, `[useLowAIList]`. A bare keyword (0 values) is kept as a block with an empty value list. The reader has no flag type; any flag meaning is for the caller ❓ (34 keywords have 0 values in at least one file). Not needed to render; OPTS can ignore.

### `.olf`

Language string table (42 files in `Languages/…`). **Status 🟡 draft** (checked 2026-12-31): structure from the install by observation; meanings ❓. No crate other than the reader imports it (grep, 2026-12-31): the game does not use it; it is a tooling reader (decision 0095, OPTS-104 Q2). `opts-catalogue` classifies `.olf` by extension only (`crates/opts-catalogue/src/extract/refs.rs:16`). **Parser:** `opts-omsi-olf` (OPTS-115, commit `8559dad1`), `opts_omsi_olf::parse(&[u8]) -> Result<OlfFile, OlfError>` (text decoding: `decode_text`). Not keyword based: there are no `[keyword]` lines, so `opts-omsi-scan` does not apply.

| Property | Observed | Evidence |
| :--- | :--- | :--- |
| Size | 88 B min, 6.0 KB median, 44.1 KB max | [C] `stat` over 42 files |
| Encoding | 21 UTF-16LE with BOM `FF FE`; 14 CP1252 and 7 UTF-8, both without BOM | [C] BOM and strict UTF-8 check over 42 files |
| Line ending | CRLF in all 42 | [C] |
| Lines per file | 3 min, 74 median, 926 max (CRLF split) | [C] |
| Header | First non-comment line: a three-letter upper-case code (`DEU`, `ENG`, `FRA`, `HUN`, `POL` seen), then TAB and 0–2 further fields. Fields after the code: 0 in 5 files, 1 in 34, 2 in 1 (40 parsed files). The meaning of the extra fields ❓ | [C] `opts-omsi-olf` census, 40 parsed files |
| Comment | Line starting with an apostrophe; ignored. ❓ Whether the game ignores them too is not verified | [C] 209 such lines in 42 files |
| Row | `<key>` TAB `<value>` [TAB `<value>` …]. The key is the first field, the values are the rest. 3 rows in the 40 parsed files have no TAB at all (❓ meaning) | [C] 4,074 rows in 40 parsed files |
| Key-less row | A line starting with TAB (empty key): 897 lines, all in the 2 unparsed files. ❓ | [C] |
| Rejected bytes | ❓ Gap: the reader rejects the five bytes that CP1252 leaves undefined (`81 8D 8F 90 9D`), so a CP1252 file that holds one fails to parse. Whether any installed file does, apart from the two unparsed ones, is not recorded | reader source, `decode.rs` |
| Control characters | ❓ Gap: any control character except TAB, CR and LF is `BinaryContent`. Whether the game accepts such a file is not known | reader source, `lib.rs` |
| Unchecked rules | ❓ Gap: key-less rows were seen only in the two unparsed files, and the reader does not check this; it accepts one in a parsed file. ❓ Gap: a comment is a line that starts with `'`; a line with leading spaces before the apostrophe is not read as a comment, and what the game does with it is not known | reader source, `lib.rs` |
| Unparsed | 2 files (of 42) have no language-code header: after a comment block the first content line has no TAB and separates words with `:`-like punctuation ❓. The reader returns `MissingLanguageCode` for them. Format variant ❓, not yet decoded | [C] |

Census command: a temporary test that called `opts_omsi_olf::parse` over every `.olf` file under the install (not committed); the per-line counts were taken with a short script over the same files. Synthetic fixtures for the reader are in `crates/opts-omsi-olf/tests/reader.rs`.

### `.ocu`

| Metadata | Value |
| :--- | :--- |
| **Status** | 🟡 Draft: structure observed on all 9 files (2026-11-29); the reader parses all 9. Reader `opts-omsi-ocu` (OPTS-112, commit `3a0cf23d`); no crate imports it (grep, 2026-12-31) |
| **Parser** | `opts_omsi_ocu::parse` (crate `opts-omsi-ocu`, OPTS-112), keyword-block, built on `opts-omsi-scan` |

"Car use" rules per line (9 files, `maps/<Map>/car_use/`) — which vehicles/tours may run.

Structure [C]: keyword-block text, CRLF, ASCII only; 8 of 9 files end with a line break. Every list keyword is closed by `[end]` on the next line. Counts by block: `[valid]` 9 (2 dates each), `[line]` 9 (7 numeric, 2 text), `[number_tour]` 1 (6 rows), `[type_tour]` 1 (1 row), `[types_prefered]` 4 (a decimal factor line, then 10 files each), `[onlytypes]` 4 (2 to 4 files each). Row shapes: `[number_tour]` rows are a numeric fleet number, a tab, and text; `[type_tour]` rows are a text field, a tab, and text ❓.

| Keyword | Lines | Meaning |
| :--- | ---: | :--- |
| `[valid]` | 2 | First and last date `yyyymmdd`. |
| `[line]` | 1 | Line name (`92`). |
| `[number_tour]` | list | Rows `<fleet number><TAB><tour name>` up to `[end]` (`3010<TAB>Mo-Fr 1`). |
| `[type_tour]` | list | Rows `<text><TAB><tour name>` up to `[end]`; the first field's meaning ❓. |
| `[types_prefered]` | 1 + N | Preference factor (`0.9`) then N vehicle files. The factor's effect ❓. |
| `[onlytypes]` | 2–4 | Restricts to the listed types (vehicle files). |
| `[end]` | 0 | Terminates a list. |

Reader: `opts_omsi_ocu::parse` returns `OcuFile` with typed `valid`, `line`, `number_tours`, `type_tours`, `types_preferred`, `only_types` and every block in `blocks`. Errors: encoding (UTF-16 mark, NUL), unterminated keyword line, list without `[end]`, malformed value. Check: the 9 installed files parse without error (census with `parse` over the install, 2026-11-29: 9 ok, 0 err). Shape counts came from a throwaway script over the install; no content is quoted here.

### `.zug`

Train consist: pairs of a vehicle file and `0`/`1` (orientation). Specified on its own page: [`.zug` — Train Consists](zug.md).

### `.amf`

**Status: 🟡 draft (OPTS-113, commit `a8088ec9`; checked 2026-12-31: no crate other than the reader imports it).** Reader: `opts_omsi_amf::parse` in `opts-omsi-amf`. Structure evidence [C], from the 43 files of the 2026-11-27 inventory (the 22 of the earlier count is stale ❓). Measured by a parse of every installed file (no output of content): 43 of 43 parse without error.

Encoding and layout [C]: all 43 files are CRLF, end with a line break, and have no BOM. 40 are pure ASCII; 3 hold bytes that decode as CP1252. No file is UTF-16. Sizes run from 89 to 5,956 bytes (45,858 in total). Lines are key/value, keyword blocks or plain list lines; no binary content.

Layout, in this order:

1. A header of `KEY=value` lines before any keyword. The five keys occur in all 43 files: `ID` (a whole number), `MAJOR`, `MINOR`, `REVISION` (whole numbers; seven `MAJOR` and eight `MINOR` values carry a trailing space) and `BETA` (`True` in 3 files, `False` in 40). The reader rejects a header line without `=`, a repeated key and a missing one of the five keys.
2. `[requires]` … `[requires_end]`, optional: 41 files. Plain lines (add-on IDs ❓); 2 lines in total across the install.
3. `[uninstall]` … `[uninstall_end]`, in all 43 files: 860 backslash-led paths in total (installed files).
4. `[feedback]`, optional: 11 files. Free text with **no** end marker; it runs to the next keyword or the end of the file. Its lines are author notes; the content is not recorded here. A feedback line may **not** start with `[`: the reader checks every line that starts with `[`, feedback included, and fails on one that does not end with `]` or that names none of the five keywords. (The scanner is looser: it reads only a line that ends in `]` as a keyword.) `[uninstall]` is required: a file without it is an error.

The section order seen in the install is `[requires]`, `[feedback]`, `[uninstall]` (11 files) or `[requires]`, `[uninstall]` (30) or `[uninstall]` alone (2). This is an observation only: the reader accepts the sections in any order. No other keyword occurs. Used by the OMSI add-on installer; not needed at run time. [H]

Parser: `opts-omsi-amf`. The header is read by the crate (the scanner ignores lines before the first keyword); the blocks come from `opts-omsi-scan`. Open ❓: what `ID` and the version numbers mean to the installer; what the `[requires]` IDs name. The scanner drops lines that start with `//` or `#` (`opts-omsi-scan`, `blocks.rs:85-87`), so the reader drops them from `[feedback]` as well; whether the game shows such lines is not measured.

### `.rdy`

**Status 🟡 draft** (checked 2026-12-31). Reader: `opts-omsi-rdy` (OPTS-110, commit `109c448a`). No crate other than the reader imports it, and no code loads the cache: `crates/opts-terrain-core/src/cut.rs:5` mentions it in a doc comment only (grep, 2026-12-31).

**Decision on the cache: keep it.** Recorded by the owner on 2026-12-21 (the decision as OPTS-104 (`docs/planning/issues/tasks/OPTS-104-spec-only-file-types-decision.md`) gives it; the ticket names the role as "owner" and no person). The decision keeps the cache as a file type; it does not add a load path. Whether OMSI regenerates a missing cache is open (Q-MS07).

**8,186** files named `tile_<x>_<y>.map.terrain_0.rdy` (2026-11-29; 5,581 earlier ❓) or `…_2.rdy` (9), and 3 further `.rdy` names; the 8,198 are all under `maps/`. The container is the **[`.o3d`](../binary/o3d.md)** format. The header is the magic `84 19`, a version byte, a flags byte and a 4-byte stamp, so 8 bytes in all for every version ≥ 4; the mesh chunk follows it. Version bytes in the installation (2026-11-29, 8,198 files): `07` on 7,403 files, `05` on 794 and `06` on 1. The flags byte is `01` (32-bit indices) on the parsed files. Each parsed file has 3,721 vertices (a 61×61 grid), 7,200 triangles (60×60×2) and one empty material. **8,197 of 8,198 parse without error.** The one that does not is version 6: the reader accepts only versions 1, 3, 4, 5 and 7, so it returns `UnsupportedVersion(6)`. Its file name is not recorded on this page yet (to be taken from the installation). They are the **cached terrain mesh** of a tile built from its `.terrain` height grid; OPTS can rebuild this from [`.map.terrain`](../map/tiles.md) instead. [C]

Parser: `opts_omsi_rdy::parse` in crate `opts-omsi-rdy` (OPTS-110). It delegates to the `.o3d` reader (`opts_omsi_binary::formats::o3d::parse`) and returns that reader's mesh under the `.rdy` name. The `.o3d` reader also repairs some damaged files (leading junk before the magic, text-mode transfer damage); the mesh does not record that a repair happened. The stamp is an opaque `u32`: the reader keeps it as the mesh's `encryption_key` unless it is `FF FF FF FF`. What the stamp means is open; see the `.o3d` page.

**Winsenburg (2026-10-26):** not every cache is the plain grid. 103 of Winsenburg's 292 caches hold more vertices (3,744 … 4,809) and other triangle counts (6,667 … 7,183): the terrain **shaped to the tile's `[spline_terrain_align]` splines**, re-meshed along their `[heightprofile]` strips (87 % of those tiles have aligned splines, the plain ones none). Vertices are `(x, height, y)` in tile metres. OPTS does the shaping itself ([terrain carving §10](../../architecture/terrain-carving.md#10-terrain-aligned-to-splines-2026-10-26)); 52 Winsenburg tiles have no cache.

### Backup copies

| Extension | Files | What it is |
| :--- | ---: | :--- |
| `.aod` | 24 | `tile_<x>_<y>.map.aod`: backup of a [map tile](../map/tiles.md) (same blocks: `[object]`, `[spline]`, `[rule]`, …; UTF-16LE). |
| `.bu` | 1,031 | `<name>.sco_backup_<date-time>.bu`: backup of a [`.sco`](sco.md) saved by the editor (`[path]`, `[phase]`, `[mesh]`, …). One is binary. |
| `.org` named `*.ttl.org` | 1 | Backup of a timetable `.ttl`. (All other `.org` are [number lists](org.md).) |
| `.maptest`/`.mapTEST`, `.chronoterrrelevant`, `.blend1`, `.bak`, `.old`, `.backup` | few | Editor/tool leftovers. |

Backups should be ignored by loaders.

### Image and authoring files

| Extension | Files | What it is |
| :--- | ---: | :--- |
| `.rra` | 74 [C] | Three families, told apart by the first bytes. **37 Windows bitmaps** (`BM`, 24 bit, 40-byte info header, pixel data at byte 54, file-size field equal to the file length) [C]. **33 keyword-text files** (UTF-8, CRLF) [C]: indented comment lines, then one `[surface]` keyword with one integer value line (21 files value 6, 12 files value 8) [C]; the meaning of the value ❓. **4 OLE2 compound files** (signature `D0 CF 11 E0`, 512-byte sectors) [C]: recognised, not read; no structure established ❓. **Status 🟡 draft** (checked 2026-12-31): reader `opts-omsi-rra` (OPTS-111, commit `f2b034ce`); no crate other than the reader imports it (grep, 2026-12-31). No ✅ mark is used for `.rra`: the coverage claimed is the three families and the reader's results, and the purpose is open (Q-MS06). Parser: `opts-omsi-rra`, `opts_omsi_rra::parse`, returning `RraFile::{Surface, Bitmap}` or `RraError::Unsupported` for the OLE2 files. Count: `find <install> -iname '*.rra' \| wc -l` (74; the earlier 36 matched one of two texture folders that hold 36 files each). `.rra` sits in texture folders next to textures. Purpose of the files ❓ (likely derived surface data). |
| `.surf` | 1,631 (files, 2026-11-29) | **Windows BMP** images beside textures. `.surf` sits next to a texture of the same name (`str_betonplatten.bmp.surf`). Purpose ❓ (likely derived surface/grip data). || `.pdn` | 695 | **Paint.NET** project files (large, binary). Authoring source, not loaded. |
| `.sfk` | 35 | **Sound Forge peak files** (`SFPK` header). Not loaded. |
| `.rpc` | 143 (2026-11-29, whole install; 142 in Vehicles and SDK only; 142 on 2026-10-04) | Repaint-tool set (`SDK/RepaintTool/…`): a list of template bitmaps plus notes. |
| `.blend`, `.xcf`, `.psd`, `.psp`, `.3ds`, `.obj`, `.mtl`, `.tif` | | Modelling/graphics sources. Not loaded. |

---

## 🧪 Examples

A `.cti` with a two-image livery (self-written):

```
[item]
Red
farbschema_tex1
body_red.dds

[item]
Red
farbschema_wheel
wheel_red.bmp

[setvar]
vis_flag
1
```

Reading: livery "Red" assigns `body_red.dds` to CTC slot `farbschema_tex1` and `wheel_red.bmp` to `farbschema_wheel`; `[setvar]` sets `vis_flag = 1` when picked.

---

## ❓ Open Questions

| ID | Question | Priority |
| :--- | :--- | :--- |
| Q-MS01 | ~~Does OMSI treat `.ovh` differently from `.bus`~~ — resolved: `.ovh` is hidden from the player vehicle selection UI (AI-only); physics and keywords follow `.bus`, with `[type]` selecting road/rail/air. | ✅ |
| Q-MS02 | `.cti`: do `[setvar]` blocks belong to the preceding `[item]` name, or to the whole file? | 🟡 Medium |
| Q-MS03 | `.hum` `[links]` field order and units; difference between the 22- and 28-value variants. | 🟡 Medium |
| Q-MS04 | `.owt` field meaning: answered for `wind`, `temp`, `clouds`, `fog`, `precip` 1–2; open for `precip` 3–5, `groundwet`, `press` (see [environment](environment.md)). | 🟢 Low |
| Q-MS05 | ~~`.zug` second value~~ — resolved: orientation (0 forward, 1 backward). | ✅ |
| Q-MS06 | `.rra` purpose (the `.surf` part is resolved: red-channel height map, ±2 cm 📚, 191 of 300 files have G=B=0). | 🟢 Low |
| Q-MS07 | `.rdy`: is the cache regenerated by OMSI if missing? | 🟢 Low |
| Q-MS08 | `.ocu` `[type_tour]` semantics. | 🟢 Low |

---

## 🌐 Community Cross-Check (M-0006)

Facts marked 📚 come from the OMSI community wiki (`reboot.omsi-webdisk.de`, CC BY-SA 4.0; facts restated, nothing copied); ✅ = confirmed in the corpus.

- **`.hum`**: `[age]` is an integer that decides **ticket eligibility** (min/max age of ticket types in `.otp`); `[voice]` names a folder under `TicketPacks\<Map>\`; `[walk_param]` = step length (m), upper-arm angle (°), arm swing, hip animation, waist animation; `[humangeom]` = foot distance and body height (m); `[mass]` in tonnes; unsupported keywords are ignored by OMSI. The wiki gives **22** values for `[links]`; the corpus has 22 in 22 files and **28 in 36 files** ✅ — the 28-value form is not on the wiki ❓ ([Q-MS03](#-open-questions)). The human model needs 13 named bones (bound with negative ids from -2 to -14 in the model `.cfg`) and a T-pose (legs parallel, arms along the lateral axis, facing forward); skin weights come from the mesh's bone chunk ([`o3d.md`](../binary/o3d.md), chunk `0x54`).
- **`.otp`**: `[ticketpack]` = probabilities for stamping, buying, talking and complaining (0–1); `[ticket]` has name (local), name (English), min age, max age, max stations (0 = unlimited), price, printer string; `[ticket_2]` adds a day-ticket flag and a purchase probability — for day tickets the probability rises linearly from 00:00 to 09:00 and then falls back to 0 by 23:59; a voice-path line points to the passenger voice folder (relative to `TicketPacks`).
- **`.ocu`**, **`.owt`**, **`.oop`**: the wiki index lists them as vehicle-to-line assignment, weather and user settings respectively (✅ consistent with the corpus).
- **`.oft`** and comments: in `.oft` files an apostrophe at line start is **not** a comment (it can be the character being defined); everywhere else `'` comments out the line (📚 comment page; ✅ 448 apostrophe-led lines in `.oft` vs 309,888 in `.osc`).

## ✅ Resolved Questions

| ID | Resolution |
| :--- | :--- |
| Q-MS01 | `.ovh` is hidden from the player vehicle selection UI (`is_playable = 0`); keywords and physics parser are identical to `.bus`; `[type]` selects simulation domain (omitted: road, `2`: rail, `3`: aircraft). |
| Q-MS05 | `.zug` second value = orientation of the vehicle in the consist (0 forward, 1 backward). |

---

## 📝 Provenance

- **Community cross-check (M-0006, 2026-10-04):** wiki pages `122-zugverkehr-in-omsi-2`, `141-ki-menschen`, `75-fahrkarten`, `18-auskommentieren`; corpus location tally of `.zug` and apostrophe-led line tally.
- **Corpus:** `/…/steamapps/common/OMSI 2/`, entire tree, scanned 2026-10-04.
- **Files inspected** (relative to the install): `Humans/aXYZ/man01.hum`, `TicketPacks/Berlin_1/Berlin_1.otp`, `laststn.osn.owt`, `option_presets/PC 2006.oop`, `Splines/DUS_BR422.zug`, `maps/Berlin-Spandau/car_use/{A_92_19890106,C_Behindertengerecht_145}.ocu`, `Sceneryobjects/ADDON_Gladbeck_Yufa/conti1.amf`, `Addons/Thueringer_Wald/Sonstiges/DIN_Narrow.oft`, `Humans/aXYZ/texture/CGirl0002/texvarianten.cti`, `Vehicles/MAN_NL_NG/Texture/Werbung_EN92/HVL.cti`, `Languages/DEU_basic.olf`, `Sceneryobjects/HB_76_Objekte/Baustelle/LKW_Kipper.ovh`, `maps/Berlin-Spandau/tile_2383_11285.map.terrain_0.rdy`.
- **Techniques:** per-extension survey (count, size range, encoding, binary-vs-text), keyword census (files per keyword, parameter-line counts) for each text type, header decode for binary types, parse of all 5,590 `.rdy` of the 2026-10-04 set with the `.o3d` walker (all pass at that run; not re-run, and superseded by the 2026-11-29 count in the `.rdy` section: 8,197 of 8,198 parse).
- **Not done:** no mutation tests; `.hum`/`.owt`/`.otp` values not exercised in OMSI.

---

**Clean-room attestation (ADR-0002):**
- No OMSI binaries were inspected.
- No GPL source code was read.
- No OMSI assets were committed.

## 🔗 Related Documents

- [`.org`](org.md), [`.bus`](vehicles/bus.md), [`.sco`](sco.md)
- [`.o3d`](../binary/o3d.md), [Map Tiles](../map/tiles.md), [Timetables](../map/timetables.md)
