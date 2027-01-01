# 01 — Installation Inventory

| Metadata | Value |
| :--- | :--- |
| **Report ID** | 01 |
| **Kind** | Knowledge hub research (docs only) |
| **Install scanned** | the OMSI 2 Steam install, referred to here as `<OMSI_ROOT>` |
| **Scan date** | 2026-11-27 |
| **Branch** | `agent/kb-inventory` (created from `master`) |
| **Status** | Draft, read-only observation |
| **Relates to** | [`formats/inventory.md`](../../src/formats/inventory.md) (scan of 2026-10-04), [`formats/overview.md`](../../src/formats/overview.md), [ADR-0002](../../src/adr/0002-clean-room-policy.md) |

---

## Scope and method

**Scope.** Every regular file and folder under `<OMSI_ROOT>`, the top-level layout, the extension census, the install-level configuration and log files, and the add-on folders. Game assets are described by name, count and size only. No asset content is quoted or copied.

**Counting.**

- File census: `find <OMSI_ROOT> -type f -printf '%s\t%p\n'` over the whole tree, with no symlink following and no folders skipped. Result: **692,016 files, 269,485,904,391 bytes (250.98 GiB)** of apparent size (`st_size`).
- Extension: the text after the last dot of the file name, lower-cased. Files with no dot are reported as "(no extension)". Result: **151 keys** (150 extensions plus "(no extension)"). Files whose extension contains upper-case letters are counted under the lower-case key (3,212 files have an upper-case extension).
- Top-level and per-folder sizes in the layout table are apparent sizes summed from the census. The add-on table uses `du -B1` (disk usage, block-based), so its sizes are slightly larger than apparent sizes.
- Folder counts (maps, vehicles, sceneries) were made with `find` at fixed depths. Each rule is stated next to its number.
- Coverage buckets in the census are my classification of the spec mapping (see the census section).

**Observation only (ADR-0002).** The scan used file metadata, names and the first lines of a few small text files (configuration, release notes, logs). No `.exe` or `.dll` was opened, run, hashed or disassembled. Two executables were compared by byte size only. No file content was copied into the repository.

**Docs read first.** ADR-0002; `formats/inventory.md` (scan of 2026-10-04, 619,821 files in scope plus 2,191 in skipped folders); `formats/overview.md` and the spec index; `text/misc-types.md` for the `.olf` encoding notes. The agreements and disagreements with the older inventory are listed in the observations section.

**Scratch.** Intermediate lists were written to the NVMe scratch folder, not into the repository and not to `/tmp`.

---

## Top-level layout

Counts are files under each folder (recursive). Size is apparent size. Notes describe what the folder holds as observed from names and sample listings.

| Folder | Files | Size (GiB) | Contents (observed) |
| :--- | ---: | ---: | :--- |
| `Sceneryobjects/` | 264564 | 58.38 | Scenery object library: `.o3d` meshes, `.sco` object definitions, textures; 204 top-level folders, 3,172 directories contain `.sco` files. |
| `Vehicles/` | 225809 | 158.92 | Vehicle packs and AI packs: `.o3d` models, `.wav` sounds, textures, `.bus`/`.hof`/`.cfg`/`.osc` definitions. 545 top-level folders; 154 contain a `.bus` file (158 directories, 1,492 `.bus` files). Also non-vehicle sound packs (e.g. `Announcements`). |
| `maps/` | 138220 | 15.56 | 47 map folders, one per map. Each holds tile files (`.map`, `.terrain`, `.water`, `.prt`), textures (`.dds`, `.bmp`), `TTData` (`.ttp`, `.ttl`, `.ttr`), `Chrono`, and a `global.cfg` (47 found). |
| `Splines/` | 40317 | 5.88 | Road and rail path library: 15,825 `.sli` splines, `.surf` surfaces, bitmaps; 94 top-level folders. |
| `TicketPacks/` | 13289 | 4.17 | Passenger voice and ticket packs: 12,602 `.wav` files, `.otp` pack definitions, `.o3d` ticket meshes; 45 folders. |
| `Addons/` | 2435 | 5.42 | 67 third-party add-on folders (table below) plus one loose text file. 1,657 of the 2,435 files are PDFs (1.52 GiB): manuals and timetables. |
| `Fonts/` | 2110 | 0.76 | Font registry: 1,061 `.oft` font definitions and 1,029 `.bmp` glyph sheets (about 811 MB of bitmaps). |
| `Tutorials/` | 1466 | 0.03 | 1,160 HTML pages and 290 JPEG images in 4 subfolders. |
| `Texture/` | 1318 | 0.46 | Shared textures: 614 `.bmp`, 329 `.dds`, 218 `.jpg`, plus `.itx`/`.ipr` texture lists. |
| `Humans/` | 481 | 0.22 | Pedestrian models and definitions in 12 folders: `.tga` textures, `.o3d` meshes, 61 `.hum` definitions, `.cti` lists. |
| `OmniNavigation/` | 423 | 0.22 | A bundled Java companion program: JRE, `.jar`, launcher `.exe`, Cygwin runtime DLLs, licence text, `version.cfg` (1.0.2.0). |
| `Money/` | 348 | 0.02 | 25 currency or money-pack folders (e.g. `*_Euro`, `DBC_Dollar`): `.o3d` coins and notes, `.cfg` files, textures. |
| `Sounds/` | 272 | 0.04 | Shared sound library: 246 `.wav` files, 25 `.cfg`, and `AI_Cars` (74 files) and `Passengers` subfolders; one `.wavx` file. |
| `Trains/` | 246 | 0.00 | 246 train consist files (`.zug`) directly in one folder. |
| `SDK/` | 202 | 0.55 | Repaint tool (`RepaintTool.exe`, DLLs) and 133 `.bmp` SDK resources. |
| `Situations/` | 91 | 0.01 | 29 saved situations (`.osn`) with previews (`.dds`), weather links (`.owt`) and descriptions (`.dsc`) in one folder. |
| `option_presets/` | 75 | 0.00 | 75 `.oop` engine option presets (graphics and performance profiles, several per add-on). |
| `Weather/` | 56 | 0.00 | Nine weather types (`.owt`), each with a `.dsc` in five languages (DEU, ENG, FRA, HUN, POL), plus `clouds.cfg` and `ICAO.txt` (104 lines). |
| (root files) | 45 | 0.08 | Install root: 45 files. Game executable and DLLs, launchers, patch tools, Steam install scripts, configuration and state files, release notes, two large BMP images. See Install-level files. |
| `Languages/` | 42 | 0.00 | String tables (`.olf`) for six language codes: DEU, ENG, FRA, HUN, POL (8 files each) and RUH (2 files). |
| `OMSI-Tools/` | 41 | 0.11 | Third-party Qt-based tool suite: installer, updater, `OMSI-Tools.exe`, `texconv.exe`, Qt6 libraries. |
| `Scripts/` | 32 | 0.00 | Engine script libraries: callback lists (`callbacklist_*.txt`), predefined variable lists (`varlist_*.txt`, `stringvarlist_*.txt`), `Info_scriptcode.txt`. |
| `template/` | 26 | 0.00 | 26 template files for authoring new content: tile, terrain, bitmap and texture samples. |
| `docs/` | 20 | 0.02 | 20 PDFs (about 19 MiB): three manuals (DE, EN, PL), a quick reference, a poster, and 15 historic route timetable sheets (`Perlschnur_*`). |
| `helper/` | 19 | 0.00 | 19 engine helper meshes (`.x`, `.o3d`: sky, sun, moon, clouds, route arrows, snow), `stars.dat`, `path.sli`. |
| `RegAddons/` | 14 | 0.00 | 14 `.ini` add-on registration records, one per registered add-on (name and article-number keys). |
| `Repaints/` | 14 | 0.08 | 14 `.pdn` Paint.NET source files for repaint templates. |
| `DEMImport/` | 12 | 0.01 | SRTM height import tool: two `.hgt` height tiles, `Import.dll`, Delphi project files, `SRTM` subfolder (skipped by old inventory rule). |
| `program/` | 10 | 0.00 | Ten `.txt` script-reference files (variable lists, callback lists, `gamectrl_axes.txt`) used by the editor or documentation (not confirmed). |
| `GUI/` | 6 | 0.00 | Six start and splash-screen bitmaps (DEU and ENG variants, editor splash). |
| `Inputs/` | 5 | 0.00 | Keyboard and gamepad configuration (`keyboard.cfg`, `keyboard_reset.cfg`, `gamectrler.cfg`) and per-language key maps (`DEU.kyb`, `ENG.kyb`). |
| `Drivers/` | 2 | 0.00 | One driver profile (`OMSI-Fan.odr`) and a placeholder image (`nopic.bmp`). |
| `plugins/` | 2 | 0.00 | One plug-in: `GPM.dll` with its variable declaration `GPM.opl`. Its log is in the root (`GPM-logfile.log`). |
| `_Straßenbahn/` | 2 | 0.02 | Tram variant: two game executables, `Omsi_current.exe` (same byte size as root `Omsi.exe`) and `Omsi_older.exe`. |
| `Temp_City_RegionBus_S200-series/` | 2 | 0.03 | Two `.pdn` files; name suggests a temporary copy of an add-on (not verified). |

**Root files (45).** Eleven DLLs (game and runtime libraries), six executables (game, launcher, patch tools, post-install helper), two large BMP images (`Karte.bmp`, `Netzplan.bmp`, 11 MB and 34 MB), three Steam install scripts (`.vdf`), eleven text files (release notes, change log, logs), two shell scripts (not shipped with the game), two PDFs, and the engine's configuration and state files. The list is in the install-level files section.

---

## Content counts

| Unit | Count | Rule used |
| :--- | ---: | :--- |
| Maps | 47 | folders directly under `maps/`; all 47 hold tile files and a `global.cfg` |
| Map tile files | 18,307 `.map` | all `.map` files under `maps/` (18,309 in the whole install; 2 lie outside `maps/`) |
| Vehicles (top-level folders) | 545 | folders directly under `Vehicles/`; not all are vehicles (e.g. `Announcements`, AI packs) |
| Vehicle folders with a `.bus` | 154 of 545 top-level folders | `find Vehicles -name '*.bus'`, first path element |
| Directories holding a `.bus` | 158 | distinct parent folders |
| `.bus` files | 1,492 | `Vehicles/` only (`find Vehicles -name '*.bus'`); 1,497 in the whole install (2026-11-29, see Re-count) |
| Scenery object folders | 3,172 directories with a `.sco` | distinct parent folders of `.sco` files; 204 top-level folders |
| Splines | 15,825 `.sli` | all `.sli` files under `Splines/` |
| Timetable files | 12,144 `.ttp`, 1,620 `.ttl`, 7,232 `.ttr` | all files of each extension in the install |
| Saved situations | 29 `.osn` | all `.osn` under `Situations/` |
| Weather types | 9 `.owt` | `Weather/*.owt`; each has a `.dsc` for each of DEU, ENG, FRA, HUN, POL (45 `.dsc`) |
| Train consists | 246 `.zug` | all in `Trains/` |
| Pedestrian definitions | 61 `.hum` | all `.hum` files |
| Language files | 42 `.olf` for 6 codes | DEU, ENG, FRA, HUN, POL (8 each); RUH (2) |
| Add-on folders | 67 | folders directly under `Addons/`; see the add-on section |
| Registered add-ons | 14 `.ini` | files in `RegAddons/` |
| Option presets | 75 `.oop` | all in `option_presets/` |
| Money packs | 25 folders | folders directly under `Money/` |
| Ticket packs | 45 folders, 67 `.otp` | folders directly under `TicketPacks/` |

---

## Extension census

Columns: extension (lower-case, as counted), file count, apparent size (human and exact bytes), and the spec page that covers it in `docs/src/formats/`. "no spec" means no page in `docs/src/formats/` names the extension. Where the page is shared with other extensions or only mentions the extension as a tool or backup file, the note says so.

Totals: **692,016 files, 269,485,904,391 bytes (250.98 GiB)**.

Coverage buckets over the census (my classification, extension count / file count):

- **Dedicated page** (a spec exists for the extension): 48 extensions, 650,838 files (94.1%).
- **Shared page, tool file or backup note**: 28 extensions, 26,494 files (3.8%).
- **No spec**: 75 extensions, 14,684 files (2.1%). These are archives, executables, third-party documents, Windows and editor leftovers, and non-OMSI data (see the install-level section).

| Extension | Files | Size | Bytes | Spec page |
| :--- | ---: | ---: | ---: | :--- |
| `.o3d` | 174722 | 5.9 GiB | 6365586060 | [o3d.md](../../src/formats/binary/o3d.md) |
| `.dds` | 117462 | 108.4 GiB | 116364708959 | [textures.md](../../src/formats/textures.md) |
| `.sco` | 61094 | 76.1 MiB | 79788459 | [sco.md](../../src/formats/text/sco.md) |
| `.bmp` | 55126 | 40.1 GiB | 43050804654 | [textures.md](../../src/formats/textures.md) |
| `.wav` | 45618 | 29.2 GiB | 31380133224 | [wav.md](../../src/formats/wav.md) |
| `.jpg` | 31067 | 3.4 GiB | 3647578163 | [textures.md](../../src/formats/textures.md) |
| `.cfg` | 22874 | 185.0 MiB | 194020602 | [cfg.md](../../src/formats/text/cfg.md) (plus vehicle, map and money sub-specs) |
| `.tga` | 21890 | 35.5 GiB | 38098102108 | [textures.md](../../src/formats/textures.md) |
| `.map` | 18309 | 2.0 GiB | 2121860657 | [tiles.md](../../src/formats/map/tiles.md) |
| `.sli` | 16878 | 18.9 MiB | 19853812 | [sli.md](../../src/formats/text/sli.md) |
| `.prt` | 16071 | 54.3 MiB | 56976481 | [tiles.md](../../src/formats/map/tiles.md) |
| `.png` | 16017 | 9.6 GiB | 10293478104 | [textures.md](../../src/formats/textures.md) |
| `.terrain` | 14974 | 212.6 MiB | 222932912 | [tiles.md](../../src/formats/map/tiles.md) |
| `.ttp` | 12144 | 18.9 MiB | 19843263 | [timetables.md](../../src/formats/map/timetables.md) |
| `.x` | 11113 | 3.1 GiB | 3362805086 | [x.md](../../src/formats/binary/x.md) |
| `.txt` | 10856 | 15.1 MiB | 15855510 | no spec as a type (varlists and lists: text/vehicles/varnamelist.md, map/lists.md) |
| `.rdy` | 8198 | 1.7 GiB | 1807842766 | [misc-types.md](../../src/formats/text/misc-types.md) |
| `.ttr` | 7232 | 93.8 MiB | 98349598 | [timetables.md](../../src/formats/map/timetables.md) |
| `.osc` | 6200 | 89.0 MiB | 93292997 | [osc.md](../../src/formats/text/vehicles/osc.md) |
| `.cti` | 3361 | 4.8 MiB | 5046809 | [repaints.md](../../src/formats/text/repaints.md) |
| `.water` | 1971 | 38.5 KiB | 39420 | [tiles.md](../../src/formats/map/tiles.md) |
| `.pdf` | 1760 | 1.6 GiB | 1699713125 | no spec (third-party document) |
| `.surf` | 1631 | 743.6 MiB | 779669416 | [textures.md](../../src/formats/textures.md) |
| `.ttl` | 1620 | 25.0 MiB | 26210463 | [timetables.md](../../src/formats/map/timetables.md) |
| `.bus` | 1497 | 11.7 MiB | 12262216 | [bus.md](../../src/formats/text/vehicles/bus.md) |
| `.bu` | 1378 | 9.1 MiB | 9552673 | [misc-types.md](../../src/formats/text/misc-types.md) (backup copies) |
| `.html` | 1318 | 2.8 MiB | 2984197 | [html.md](../../src/formats/html.md) |
| `.ovh` | 1265 | 4.5 MiB | 4738050 | [misc-types.md](../../src/formats/text/misc-types.md) |
| `.db` | 1207 | 131.1 MiB | 137519104 | no spec |
| `.oft` | 1062 | 2.5 MiB | 2630974 | [fonts.md](../../src/formats/text/fonts.md) |
| `.dsc` | 943 | 677.6 KiB | 693909 | [environment.md](../../src/formats/text/environment.md) |
| `.pdn` | 838 | 1.7 GiB | 1793125952 | [misc-types.md](../../src/formats/text/misc-types.md) (authoring tool file) |
| `.hof` | 626 | 49.5 MiB | 51940421 | [hof.md](../../src/formats/text/vehicles/hof.md) |
| `.org` | 399 | 1.5 MiB | 1526032 | [org.md](../../src/formats/text/org.md) |
| `.blend` | 390 | 169.7 MiB | 177938388 | [misc-types.md](../../src/formats/text/misc-types.md) (authoring tool file) |
| `.zug` | 268 | 63.9 KiB | 65401 | [zug.md](../../src/formats/text/zug.md) |
| `.hole` | 260 | 228.5 KiB | 233958 | [tiles.md](../../src/formats/map/tiles.md) |
| `.bak` | 226 | 42.7 MiB | 44739008 | [misc-types.md](../../src/formats/text/misc-types.md) (backup copies) |
| (no extension) | 196 | 107.7 MiB | 112886923 | no spec |
| `.psd` | 185 | 4.2 GiB | 4558499549 | [misc-types.md](../../src/formats/text/misc-types.md) (authoring tool file) |
| `.dll` | 154 | 135.8 MiB | 142384312 | no spec (executable or plug-in library, not opened; plug-in is covered by opl.md) |
| `.rpc` | 143 | 59.5 KiB | 60977 | [repaints.md](../../src/formats/text/repaints.md) |
| `.blend1` | 113 | 36.6 MiB | 38333340 | [misc-types.md](../../src/formats/text/misc-types.md) (authoring tool file, backup) |
| `.owt` | 86 | 64.0 KiB | 65514 | [environment.md](../../src/formats/text/environment.md) (weather) |
| `.osn` | 79 | 5.5 MiB | 5738279 | [environment.md](../../src/formats/text/environment.md) (situations) |
| `.oop` | 75 | 115.0 KiB | 117746 | [misc-types.md](../../src/formats/text/misc-types.md) (option presets) |
| `.rra` | 74 | 8.2 MiB | 8546673 | [misc-types.md](../../src/formats/text/misc-types.md) |
| `.otp` | 67 | 162.7 KiB | 166622 | [ticketpacks.md](../../src/formats/text/ticketpacks.md) |
| `.hum` | 61 | 60.5 KiB | 61903 | [humans.md](../../src/formats/text/humans.md) |
| `.zip` | 57 | 1021.7 MiB | 1071376231 | no spec |
| `.ini` | 50 | 45.1 KiB | 46144 | no spec (community-crosscheck only) |
| `.amf` | 43 | 44.8 KiB | 45858 | [misc-types.md](../../src/formats/text/misc-types.md) |
| `.exe` | 43 | 112.2 MiB | 117613776 | no spec (executable, not opened) |
| `.md` | 43 | 257.8 KiB | 264003 | no spec (documentation) |
| `.olf` | 42 | 376.8 KiB | 385894 | [misc-types.md](../../src/formats/text/misc-types.md) |
| `.sfk` | 35 | 27.0 KiB | 27608 | [misc-types.md](../../src/formats/text/misc-types.md) (sound tool file) |
| `.ds_store` | 33 | 257.1 KiB | 263292 | no spec |
| `.rar` | 33 | 354.9 MiB | 372166517 | no spec |
| `.psp` | 30 | 330.8 MiB | 346908568 | [misc-types.md](../../src/formats/text/misc-types.md) (authoring tool file) |
| `.maptest` | 26 | 17.7 MiB | 18540469 | [misc-types.md](../../src/formats/text/misc-types.md) (backup copies) |
| `.aod` | 24 | 4.8 MiB | 5032138 | [misc-types.md](../../src/formats/text/misc-types.md) (backup copies) |
| `.xcf` | 22 | 68.1 MiB | 71423572 | [misc-types.md](../../src/formats/text/misc-types.md) (authoring tool file) |
| `.xlsx` | 21 | 645.9 KiB | 661409 | no spec |
| `.obj` | 20 | 10.5 MiB | 10979395 | [misc-types.md](../../src/formats/text/misc-types.md) (authoring tool file) |
| `.modd` | 19 | 7.1 KiB | 7260 | no spec |
| `.chronoterrrelevant` | 18 | 288 B | 288 | [chrono.md](../../src/formats/map/chrono.md) (suffix on tile files) |
| `.mp3` | 18 | 627.1 KiB | 642187 | no spec |
| `.properties` | 18 | 83.8 KiB | 85780 | no spec |
| `.jpeg` | 15 | 4.4 MiB | 4568392 | [textures.md](../../src/formats/textures.md) |
| `.mtl` | 15 | 7.9 KiB | 8099 | [misc-types.md](../../src/formats/text/misc-types.md) (authoring tool file) |
| `.tif` | 15 | 136.9 MiB | 143596619 | [misc-types.md](../../src/formats/text/misc-types.md) (authoring tool file) |
| `.jar` | 13 | 17.7 MiB | 18543929 | no spec |
| `.url` | 13 | 1.8 KiB | 1845 | no spec |
| `.blend2` | 11 | 5.7 MiB | 5950952 | [misc-types.md](../../src/formats/text/misc-types.md) (authoring tool file, backup) |
| `.xml` | 11 | 41.2 MiB | 43241141 | no spec |
| `.ba` | 10 | 85.5 KiB | 87572 | no spec |
| `.cmd` | 10 | 402 B | 402 | no spec |
| `.ipr` | 10 | 3.9 KiB | 3990 | [ipr.md](../../src/formats/ipr.md) |
| `.itx` | 10 | 13.8 KiB | 14136 | [itx.md](../../src/formats/itx.md) |
| `.backup` | 9 | 8.2 MiB | 8629719 | [misc-types.md](../../src/formats/text/misc-types.md) (backup copies) |
| `.ocu` | 9 | 2.4 KiB | 2476 | [misc-types.md](../../src/formats/text/misc-types.md) |
| `.3ds` | 8 | 705.5 KiB | 722483 | [misc-types.md](../../src/formats/text/misc-types.md) (authoring tool file) |
| `.bat` | 8 | 8.3 KiB | 8509 | no spec |
| `.bkp` | 8 | 790.0 KiB | 808974 | [misc-types.md](../../src/formats/text/misc-types.md) (backup copies) |
| `.policy` | 8 | 13.7 KiB | 14004 | no spec |
| `.ttf` | 8 | 2.0 MiB | 2068932 | no spec |
| `.off` | 7 | 4.9 KiB | 4976 | [off.md](../../src/formats/off.md) |
| `.cpt` | 6 | 17.0 MiB | 17849020 | no spec |
| `.lnk` | 6 | 8.7 KiB | 8952 | no spec |
| `.7z` | 5 | 196.6 MiB | 206188956 | no spec |
| `.dat` | 5 | 494.1 KiB | 505971 | [dat.md](../../src/formats/dat.md) |
| `.ico` | 5 | 348.6 KiB | 356990 | no spec |
| `.old` | 5 | 364.6 KiB | 373314 | [misc-types.md](../../src/formats/text/misc-types.md) (backup copies) |
| `.xsli` | 5 | 2.1 MiB | 2201158 | [xsli.md](../../src/formats/xsli.md) |
| `.h0` | 4 | 665.2 KiB | 681212 | no spec |
| `.tmp` | 4 | 256 B | 256 | no spec |
| `.dae` | 3 | 52.5 KiB | 53749 | no spec |
| `.gif` | 3 | 427.4 KiB | 437653 | no spec |
| `.hdp` | 3 | 10.7 KiB | 10974 | no spec |
| `.sichtbar` | 3 | 822 B | 822 | [sichtbar.md](../../src/formats/sichtbar.md) |
| `.unsichtbar` | 3 | 822 B | 822 | [sichtbar.md](../../src/formats/sichtbar.md) |
| `.vdf` | 3 | 1.5 KiB | 1566 | no spec |
| `.ace` | 2 | 965.3 KiB | 988516 | no spec |
| `.alt` | 2 | 8.0 MiB | 8388864 | no spec |
| `.back` | 2 | 123.1 KiB | 126060 | no spec (backup of a font bitmap) |
| `.docx` | 2 | 42.4 MiB | 44437378 | no spec |
| `.hgt` | 2 | 5.5 MiB | 5769604 | no spec |
| `.jfc` | 2 | 50.1 KiB | 51347 | no spec |
| `.kennz` | 2 | 412 B | 412 | [kennz.md](../../src/formats/kennz.md) |
| `.kyb` | 2 | 2.6 KiB | 2668 | [kyb.md](../../src/formats/kyb.md) |
| `.lib` | 2 | 916.0 KiB | 938014 | no spec |
| `.pkf` | 2 | 82.6 KiB | 84580 | no spec |
| `.sh` | 2 | 2.1 KiB | 2183 | no spec |
| `.swatch` | 2 | 20.1 KiB | 20628 | no spec |
| `.template` | 2 | 6.1 KiB | 6220 | no spec |
| `.5` | 1 | 12.3 KiB | 12580 | no spec |
| `.55` | 1 | 655 B | 655 | no spec |
| `.59` | 1 | 796 B | 796 | no spec |
| `.access` | 1 | 3.9 KiB | 3997 | no spec |
| `.ai` | 1 | 1.9 MiB | 2008180 | no spec |
| `.bfc` | 1 | 3.8 KiB | 3852 | no spec |
| `.certs` | 1 | 1.2 KiB | 1273 | no spec |
| `.cpl` | 1 | 197.5 KiB | 202240 | no spec |
| `.dds_` | 1 | 512.1 KiB | 524416 | [textures.md](../../src/formats/textures.md) (variant name) |
| `.dof` | 1 | 2.3 KiB | 2403 | no spec |
| `.~dpr` | 1 | 6.3 KiB | 6425 | no spec |
| `.dpr` | 1 | 6.3 KiB | 6456 | no spec |
| `.dproj` | 1 | 5.7 KiB | 5837 | no spec |
| `.fbx` | 1 | 19.4 KiB | 19852 | no spec |
| `.identcache` | 1 | 75 B | 75 | no spec |
| `.ja` | 1 | 2.7 KiB | 2796 | no spec |
| `.jsa` | 1 | 14.4 MiB | 15073280 | no spec |
| `.jxr` | 1 | 104.2 KiB | 106688 | no spec |
| `.libraries` | 1 | 0 B | 0 | no spec |
| `.local` | 1 | 62 B | 62 | no spec |
| `.log` | 1 | 803 B | 803 | no spec |
| `.manifest` | 1 | 645 B | 645 | no spec |
| `.neu` | 1 | 18.9 KiB | 19366 | no spec (backup of a .hof) |
| `.o3d_` | 1 | 157.5 KiB | 161261 | [o3d.md](../../src/formats/binary/o3d.md) (variant name; not parsed) |
| `.odr` | 1 | 546 B | 546 | no spec |
| `.odt` | 1 | 12.3 KiB | 12637 | no spec |
| `.opl` | 1 | 4.5 KiB | 4568 | [opl.md](../../src/formats/text/opl.md) |
| `.pdnbak` | 1 | 2.4 MiB | 2517783 | no spec |
| `.pdnsave` | 1 | 2.4 MiB | 2506101 | no spec |
| `.res` | 1 | 1.3 KiB | 1292 | no spec |
| `.security` | 1 | 38.7 KiB | 39604 | no spec |
| `.src` | 1 | 10.4 KiB | 10644 | no spec |
| `.tga_berlin` | 1 | 16.0 MiB | 16802355 | [textures.md](../../src/formats/textures.md) (suffix variant) |
| `.tool` | 1 | 379 B | 379 | no spec |
| `.wavx` | 1 | 258.2 KiB | 264420 | [wav.md](../../src/formats/wav.md) (odd extension, see Observations) |
| `.xx1` | 1 | 39.0 KiB | 39927 | no spec |

---

## Add-ons

`Addons/` holds **67 folder** entries and one loose text file (`TH_Wald_Changelog_V1.2.txt`). The folder contents are of several kinds: game-content packs (meshes, textures, scripts, timetables), documentation (1,657 PDFs, 1.52 GiB), and editing material (Paint.NET `.pdn` and Photoshop `.psd` sources). Sizes below are `du` disk usage.

Apparent total of the `Addons/` tree: 5,823,751,987 bytes (5.42 GiB).

| Add-on folder | Size (MiB, disk usage) |
| :--- | ---: |
| Metropole RUHR | 907.7 |
| Halycon_AI_Pack_7 | 808.0 |
| MAN Stadtbus Serie | 648.2 |
| Bad_Huegelsdorf_2020 | 341.0 |
| Bremen-Nord | 317.1 |
| Thueringer_Wald | 265.1 |
| Citybus o530 by Kajosoft | 203.3 |
| Städtedreieck21 V2 | 177.4 |
| Ahlheim 5 | 173.9 |
| Grand Paris-Moulon | 158.0 |
| Lemmental_Neuenbreid | 151.4 |
| Citybus 628c 628g LF by Kajosoft | 114.1 |
| Citybus o530 Facelift by Kajosoft | 98.8 |
| VanHool Generation Reihe | 87.4 |
| Saint-Servan | 86.4 |
| HafenCity | 69.4 |
| O405 | 49.0 |
| Projekt Gladbeck | 49.0 |
| Heuliez-GXx17 | 48.1 |
| Berlin BRT | 44.9 |
| Express 91.06 | 42.7 |
| IVECOBUS-Interurbain-Generation | 42.6 |
| City_RegionBus_S200-series | 42.4 |
| Chicago Downtown | 41.2 |
| Irisbus-Low-Entry | 40.5 |
| Berlin X10 | 37.2 |
| IVECO-Low-Entry | 35.8 |
| Crealis-Fam-3rd | 33.2 |
| Rheinhausen | 32.9 |
| Lucerne_Line_24 | 28.5 |
| Wien 1 - Linie 24A | 25.9 |
| Wien 2 - Linie 23A | 24.7 |
| Ahlheim 4 | 21.1 |
| Heuliez-GX327 | 21.0 |
| Blue Solutions | 20.6 |
| Stadtbus-0305 | 20.2 |
| Drei Generationen - Gelenkbusse fuer OMSI2 | 19.4 |
| Hamburg Day And Night | 18.8 |
| Wien-Der-Hochflurbus-LU200 | 18.1 |
| Urbino Stadtbus | 15.2 |
| Mallorca | 11.7 |
| Valiant_Citybus_Family | 11.5 |
| Valiant Citybus Family | 11.4 |
| Aachen | 11.1 |
| Citybus-S31X | 10.9 |
| Doppelgelenkbus AGG 300 | 10.7 |
| Munich-City | 10.6 |
| Hamburger Buspaket | 8.6 |
| Halycon_AI_Pack_2 | 8.1 |
| Halycon_AI_Pack_4 | 7.9 |
| Munich-Demo | 7.8 |
| O305G | 7.7 |
| Strassenbahn NF6D | 7.4 |
| Wuppertal | 6.9 |
| K-Bergbahn | 6.5 |
| Hohenkirchen | 5.8 |
| IVECO-Urbanway | 5.2 |
| HH_EBus | 4.9 |
| Dusseldorf | 4.8 |
| MAN Stadtbus New Lions City | 4.6 |
| Koeln | 3.9 |
| HEULIEZ-GXx37-Elektro | 3.5 |
| Hamburg Linie 20 | 3.1 |
| C2-Fam_Vol-1 | 1.8 |
| KI Traffic Addon Pack 1 | 1.5 |
| Ruhrau V2 | 0.8 |
| Studio Polygon Lite | 0.0 |

**Registered add-ons.** `RegAddons/` has one `.ini` per registered add-on (14 files). Each `[addon.0]` section holds a display name, a shop article number, a Steam name and a Steam article number. The 14 registered names are: Doppelgelenkbus AGG 300; HafenCity; Hamburg Linie 20; MAN Stadtbusfamilie; Wien; Chicago Downtown; Drei Generationen; Hamburg; O305G; O405; Projekt Gladbeck; Stadtbus O305; Vienna 1 - Route 24A; Vienna 2 - Route 23A. Only 14 of the 67 folders are registered, and the registered names do not map one-to-one to folder names.

---

## Install-level files

Files at the install root and install-wide folders that configure, log or install the game. Descriptions are in my own words. None of these files was modified.

| File | What it is (observed) | Notes |
| :--- | :--- | :--- |
| `addons.ini` | Install-level add-on list, normally read by the add-on loader | Zero bytes. Present but empty. |
| `envir.cfg` | Environment parameters: sky texture set by time of day, twilight angles, colour of the three light sources (direct sun, secondary sky light, scattered light) | 214 lines, German comments, single-byte legacy encoding (not UTF-8). Sections are bracketed keys such as `[sky_textures]` and `[twilight_start_end]`. |
| `options.cfg` | Engine options and last-used state: last map (`global.cfg` path), last driver profile, last weather station code (ICAO), flags for collision and wear, ticket selling, font, and an internet radio stream | 151 lines, rewritten by the game. Last write 2026-11-17, the same day as the engine log. The radio URL is a personal setting and is not reproduced here. |
| `laststn.osn` | The "last situation" autosave written by the game when it is closed: name, description, date and time, map, centre tile, camera | UTF-16 text (characters separated by NUL bytes). Companion of the situation format. |
| `laststn.osn.owt` | Weather of the last situation: fog, wind, temperature, pressure, clouds, precipitation | 38 lines, single-byte text, bracketed sections. Same shape as the `Weather/*.owt` files. |
| `installscript.vdf` | Steam install script for the base game: writes the install path, article number and version 2.0 under the Aerosoft registry key, and carries a signature block | Consumed by the Steam installer, not by the game (inference from the file's role). |
| `installscript_luzern.vdf` | Steam install script for one add-on: runs `OmsiPostInstallationScript.exe` after install | Signature block present. |
| `installscript_gladbeck.vdf` | Steam install script for the Gladbeck add-on: runs `GladbeckSteamInstallation.exe` on install and with `/uninstall` on removal | Signature block present. |
| `docs/` | 20 PDFs (19 MiB): three manuals (DE, EN, PL), a quick reference, a poster, and 15 route timetable sheets named `Perlschnur_*` | Documentation only. |
| `Readme_Liesmich_2.00.0NN.txt` (9 files) | Release notes for patch builds 2.00.006 to 2.00.024, with a German section (the English part was not checked) | File dates 13 Jul in the install. |
| `Change-Log_Patch_1.1_EN.txt` | Change log for the Vienna LU 200 add-on, version 1.1 | Says the add-on was built for OMSI version 2.1. |
| `logfile.txt` | Engine log, one run per start: header with date and `Version: 2.3.004`, then timestamped information lines | Written at each run; last run 2026-11-17. |
| `GPM-logfile.log` | Log of the GPM plug-in (see `plugins/`): thread start, save-file check, map loading, connection messages | Written at each run; last run 2026-11-17. |
| `Omsi.exe`, `Omsi.exe.Backup` | Game executable and its backup | Both 8,503,440 bytes. Not opened. |
| `Launcher.exe`, `4gb_patch.exe`, `OMSI 2 Patch Changer.exe` | Start and patch tools | Not opened. |
| `OmsiPostInstallationScript.exe` (+ `.manifest`), `GladbeckSteamInstallation.exe` | Post-install helpers called by the Steam scripts | Not opened. |
| `BaseType.dll`, `d3dx9.dll`, `dxerr9.dll`, `fontsPr.dll`, `ode.dll`, `qtintf.dll`, `qtintf70.dll`, `libssl-1_1.dll`, `libcrypto-1_1.dll`, `steam_api.dll`, `Interop.IWshRuntimeLibrary.dll` | Game and runtime libraries | Not opened. |
| `bash_script.sh`, `hof_organizer.sh` | Shell scripts not shipped with the game. They move `.hof` files into a separate folder under `Vehicles/` and create symbolic links to `.bus` folders | Local helper scripts. Not run. One of them contains an absolute path to a different machine. |
| `Karte.bmp`, `Netzplan.bmp`, `ReadMe_Waldhofen.pdf` | Two large images (11 MB, 34 MB) and a readme, all dated 2016 | Contents not inspected. Purpose not established. |
| `Drivers/`, `Inputs/`, `GUI/`, `Languages/`, `Fonts/` | Per-user and per-language configuration; see the census | `Inputs/keyboard.cfg` and `gamectrler.cfg` hold the key and controller bindings. |
| `plugins/GPM.dll`, `plugins/GPM.opl` | Plug-in library and its variable declaration | The `.dll` is not opened. The `.opl` is covered by [`text/opl.md`](../../src/formats/text/opl.md). |
| `OmniNavigation/` | Bundled Java navigation companion with its own runtime (JRE, Cygwin DLLs, `version.cfg` reading 1.0.2.0) | Separate program. |
| `OMSI-Tools/` | Third-party tool suite (installer, updater, Qt-based GUI, texture converter) | Separate program. |

---

## Re-count 2026-11-29 (OPTS-105, OPTS-107)

**Command.** Read-only. Names, folder paths and the text of `global.cfg` files only; no asset is opened or copied (ADR-0002). Stdlib Python, committed as [`scripts/install_counts.py`](../../../scripts/install_counts.py) (unit tests in `scripts/test_install_counts.py`):

```
python3 scripts/install_counts.py --install "<OMSI_ROOT>" --tiles --date 2026-11-29
python3 scripts/install_counts.py --install "<OMSI_ROOT>" --suffix .map --suffix .wav --suffix .sli --suffix .o3d.hole ...
```

The file figures were produced with the default suffix list (`.bus`, `.osc`, `.wav`, `.rdy`, `.prt`, `.map.prt`, `.terrain`, `.hole`, `.o3d.hole`, `.dat`, `.off`, `.oft`, `.zug`, `.org`, `.cti`, `.hum`, `.otp`, `.sli`, `.surf`, `.rpc`) plus `.map`, `.o3d`, `.sco`, `.ttp`, `.ttl`, `.ttr`, `.cfg`, `.oop`, `.osn`, `.owt`. Definitions: **all** = file name ends with the suffix, case-insensitive; **exact** = ends with the suffix in lower case; symlinks are not followed. "Whole install" is the whole `OMSI 2` tree. Folder splits are made with the same rule on the first path element.

Earlier figures are from the 2026-10-04 inventory and the 2026-11-27 census (this report). A figure is **explained** when a definition or folder scope reproduces it exactly, and **unexplained** (❓) when none tested does. Nothing in a spec was changed where the new count could not be re-run.

| Extension | Earlier figure (source) | Re-count 2026-11-29 | Split of the re-count | Status |
| :--- | :--- | ---: | :--- | :--- |
| `.bus` | 1,492 (this report, content table) | 1,497 | `Vehicles/` 1,492; `Sceneryobjects/` 5 | 1,492 explained: `Vehicles/` scope (the content-table row is now labelled that way). 1,485 in 02 unexplained ❓ |
| `.map` | 18,307 (content table); 18,309 (census) | 18,309 | `maps/` 18,307; 2 outside `maps/` | Explained by folder scope |
| `.osc` | 5,821 (02, inventory) | 6,200 | `Vehicles/` 4,918; `Sceneryobjects/` 1,262; `Scripts/` 18; `Splines/` 2 | Unexplained ❓ (no folder scope gives 5,821) |
| `.wav` | 42,375 (`wav.md`, 2026-10-04) | 45,618 | `Vehicles/` 32,430; `TicketPacks/` 12,602; `Sceneryobjects/` 340; `Sounds/` 246 | Unexplained ❓; the `wav.md` tables are not re-run |
| `.rdy` | 5,590 (`misc-types.md`, inventory) | 8,198 | all in `maps/`: 8,186 `*.map.terrain_0.rdy`, 9 `*.map.terrain_2.rdy`, 3 other names | 8,198 is the census figure (explained, whole install). 5,590 unexplained ❓ |
| `.prt` | 13,341 (`tiles.md`); 13,344 (inventory) | 16,071 | all in `maps/`; 16,060 are `tile_<x>_<y>.map.prt`; 4,023 of the 16,060 are empty | 16,071 vs 16,060: the 11 non-tile names. 13,341 and 13,344 unexplained ❓ |
| `.terrain` | 12,273 (`tiles.md`) | 14,974 | `maps/` 14,973; `template/` 1; 14,967 named `tile_<x>_<y>.map.terrain`, all 14,888 bytes | Unexplained ❓; the "all 14,888 bytes" finding holds on the 14,967 |
| `.hole` / `.o3d.hole` | 147 (`tiles.md`, inventory) | 260 `.hole`; 259 `.o3d.hole` | all in `Sceneryobjects/`; the one plain `.hole` is not `.o3d.hole` | 147 unexplained ❓. The spec's "`.hole` 260" and "`.o3d.hole` 147" are now 260 and 259 |
| `.dat` | 1 (`dat.md`); 1 (inventory) | 5 | `helper/` 1 (`stars.dat`); `OmniNavigation/` 2 (Java `tzdb.dat`, `public_suffix_list.dat`); `OMSI-Tools/` 2 | Explained: `dat.md` counts OMSI's own catalogue only |
| `.off` | 5 (`off.md`, inventory) | 7 | `Sceneryobjects/` 5 (`werbungen_originale.off`); `Vehicles/` 2 (`testanstrich.cti.off`) | 5 explained; the 2 `.cti.off` names are not in the 2026-10-04 list. Date of their appearance ❓ |
| `.oft` | 1,062 (census); 1,061 (Fonts report) | 1,062 | `Fonts/` 1,061; `Addons/` 1 | Explained: 1,061 is `Fonts/` |
| `.zug` | 268 (census); 245 and 208 (other) | 268 | `Trains/` 246; `Vehicles/` 14; `Splines/` 8 | 246 is `Trains/`. 245 and 208 unexplained ❓ |
| `.org` | 385 (inventory) | 399 | `Vehicles/` 397; `maps/` 1; `Sceneryobjects/` 1 | Unexplained ❓ |
| `.cti` | 3,152 (`misc-types.md`); 3,361 (census) | 3,361 | `Vehicles/` 3,237; `Sceneryobjects/` 100; `Humans/` 24 | 3,361 explained; 3,152 unexplained ❓ |
| `.hum` | 58 (`misc-types.md`); 61 (census) | 61 | `Humans/` 61 | 61 explained; 58 unexplained ❓ |
| `.otp` | 59 (`misc-types.md`); 56 (other); 67 (census) | 67 | `TicketPacks/` 67 | 67 explained; 59 and 56 unexplained ❓ |
| `.sli` | 12,382 (`sli.md`); 15,825 (census, `Splines/`) | 16,878 | `Splines/` 15,825; `Sceneryobjects/` 1,052; `helper/` 1 | 15,825 is `Splines/` (explained); 12,382 unexplained ❓ |
| `.surf` | 1,182 (inventory); 1,280 (`misc-types.md`); 1,631 (census) | 1,631 | `Splines/` 978; `Sceneryobjects/` 647; `Texture/` 6 | 1,631 is the whole install. 1,182 and 1,280 unexplained ❓ |
| `.rpc` | 77 (inventory); 142 (`misc-types.md`); 143 (census) | 143 | `Vehicles/` 77; `SDK/` 65; `Sceneryobjects/` 1 | Explained: 77 is `Vehicles/`; 142 is `Vehicles/` plus `SDK/` |

**Tile figures (OPTS-105).** Two different questions, each with its own count. Both are re-run with `--tiles`; the per-map rows of the output give each map's listed, present, missing and named-elsewhere count.

1. **Presence: which listed tiles are on disk** (the reference scan, [report 04](04-reference-graph.md)). Listed tiles are the `[map]` records (x, y, file) of the 47 root `global.cfg` files, 16,523 in all. A listed tile is **present** when its file exists in the same map folder. Result (2026-11-29): **14,459 of 16,523 present (87.5 %), 2,064 missing.** Exact-case and case-insensitive matching agree (both 14,459). Unique listed files give 14,428 present; the 31 difference is duplicate `[map]` records. Tile files on disk: 15,118 `tile_<x>_<y>.map`, of which 690 are not listed by any `global.cfg`.
2. **Requirement: which listed tiles OMSI requires** (the wording of spec Q-G04). A file scan cannot show that OMSI needs a tile. The closest proxy is whether a route, timetable or list of the same map names the tile: the script checks every `.ttp`, `.ttl`, `.ttr`, `.txt`, `.cfg`, `.osn`, `.dsc` and `.owt` outside `global*.cfg`. Result: **0 of the 2,064 missing tiles are named**, so no missing tile is shown to be required by a route. Whether any listed tile is required by a route is **❓ open**; it needs an in-game test (remove one missing tile's entry or add its file and see whether the route changes).

**Not reproduced (OPTS-105).** The spec figure "11,471 of 16,639 listed tiles present" (`global-cfg.md` Q-G04, `tiles.md` Q-M09) does not match this install on any scope tested: root `global.cfg` (16,523 entries), all `global*.cfg` at any depth (21,197 `[map]` records, most in variant folders), or all `*.cfg` (same). The 36 entries whose coordinates differ from their file name do reproduce (the spec's "36 do not match"), so the parser agrees with the spec on those; the total differs by 116 records. Cause unexplained ❓, possibly an earlier install state.

---

## Observations and open questions

**Observations**

1. **Size and file count.** The install holds 692,016 files and 250.98 GiB. Textures dominate by bytes: `.dds` 108.4 GiB, `.bmp` 40.1 GiB, `.tga` 35.5 GiB. Wave audio (`.wav`, 29.2 GiB) is fourth. `.o3d` is the largest mesh type, at 174,722 files and 5.9 GiB.
2. **Drift from the 2026-10-04 inventory.** The older inventory counted 619,821 files in scope plus 2,191 in skipped folders, 622,012 in total. Today's count is 692,016, which is +70,004 (+11.3%). Examples: `.o3d` 165,766 in scope then, 174,722 now; `.dds` 99,420 then, 117,462 now; `.bmp` 45,374 then, 55,126 now. Part of the difference is the skipped-folder rule in the older scan (which excluded 2,191 files). The rest is content added since the scan. The older inventory also reports 122 extensions; this census finds 151 keys.
3. **Mapping differences from the older inventory.** The overview index points `.zug` to a dedicated page ([`text/zug.md`](../../src/formats/text/zug.md)); the older inventory filed it under misc-types. The same applies to `.owt` and `.dsc` (weather), and `.osn` (situations), which are covered by [`text/environment.md`](../../src/formats/text/environment.md). This census uses the dedicated or more specific page in each case. `.cti` is also covered by [`text/repaints.md`](../../src/formats/text/repaints.md).
4. **Encoding of the install's own files.** `laststn.osn` is UTF-16 (NUL-interleaved characters). `envir.cfg` and the `.owt` files are single-byte text with German characters that are not valid UTF-8. The older `misc-types.md` reports a mix of UTF-16LE, CP1252 and UTF-8 among the 42 `.olf` files; I have not re-verified that count.
5. **Non-ASCII names.** At least one top-level folder (`_Straßenbahn`) and several add-on and weather names contain non-ASCII characters (umlauts). Any path handling must accept Unicode.
6. **Non-OMSI payload.** The install carries content that is not OMSI data: 1,188 `Thumbs.db` files, 33 `.DS_Store` files, 1,657 PDFs in `Addons/` (1.52 GiB), archives (`.zip`, `.rar`, `.7z`, `.ace`), editor sources (`.psd`, `.pdn`, `.xcf`, `.blend`), and Windows shortcuts (`.lnk`, `.url`).
7. **Duplicate-looking add-on folders.** `Valiant_Citybus_Family` and `Valiant Citybus Family` both exist. `Munich-City` and `Munich-Demo` are separate folders. `Citybus o530 by Kajosoft` and `Citybus o530 Facelift by Kajosoft` are different products.
8. **Name correlations (not requirements).** `options.cfg` names `maps\Ahlheim 5` as the last map, and `Addons/` has `Ahlheim 5` and `Ahlheim 4`. `Money/` has per-city folders (e.g. `Gladbeck_Euro`, `Dusseldorf_Euro`) that match map and add-on names. These are name matches only. The install does not state which add-on a map requires.
9. **Mirror executables.** `Omsi.exe` and `Omsi.exe.Backup` have the same byte size, as do `Omsi.exe` and `_Straßenbahn/Omsi_current.exe`. `Omsi_older.exe` in the same folder differs. Byte size is the only comparison made.
10. **Language set.** Six language codes appear. `RUH` has only two files, which suggests a partial or regional pack. Language codes in file names are the only language signal in the install.

**Open questions**

| ID | Question | Why it is open |
| :--- | :--- | :--- |
| Q-I01 | Which engine version is installed? The log says `2.3.004`, the readme series ends at `2.00.024`, and the add-on change log says "OMSI version 2.1". | Only file-name and text evidence. The executable was not inspected (ADR-0002). |
| Q-I02 | What is the function of `laststn.osn.owt` versus `Weather/*.owt`? | Structure is similar. Behavioural testing is needed. |
| Q-I03 | Does the engine read `addons.ini`? It is zero bytes. | Only the name and the empty size are observed. |
| Q-I04 | Which add-ons does each map require? | No manifest in the install lists dependencies. Name matches are not proof. |
| Q-I05 | Are the `.hof` folders moved by the local scripts (`.hof Dateien`, `-hof Dateien`) ever read by the game? | The scripts exist, but the game's lookup path is unknown. |
| Q-I06 | What are `Karte.bmp`, `Netzplan.bmp` and `ReadMe_Waldhofen.pdf` for? | Names and dates only. |
| Q-I07 | Do `Valiant_Citybus_Family` and `Valiant Citybus Family` duplicate each other? | Needs a content comparison (name, file list), not a hash. |
| Q-I08 | Is the `RUH` language pack complete? | Two files against eight for the others. |

---

## Terms this report introduces

- **Install root** — the top folder of the OMSI 2 install, holding the executables, DLLs, configuration and state files alongside the content folders.
- **Content folder** — a top-level folder holding game content (`maps`, `Vehicles`, `Sceneryobjects`, `Splines`, `Humans`, and so on), as opposed to executables and configuration.
- **Add-on folder** — a folder directly under `Addons/`, holding a third-party content pack. Registered add-ons have a record in `RegAddons/`.
- **Registration record** — an `.ini` file in `RegAddons/` that names an installed add-on and its shop and Steam article numbers.
- **Install script** — a Steam `.vdf` file that tells the Steam installer what to write and which helper program to run.
- **Last situation** — the `laststn.osn` autosave, written when the game closes, that restores the last state at the next start.
- **Engine log** — `logfile.txt` at the install root, appended at each run, with a version line and timestamped messages.
- **Plug-in** — a `.dll` in `plugins/` with a matching `.opl` variable declaration; here `GPM`.
- **Spec coverage bucket** — the three-way split (dedicated page, shared or tool note, no spec) used to describe how much of the install the format specs reach.
- **Non-OMSI payload** — files in the install that the engine does not read (PDFs, archives, editor sources, Windows metadata).
- **Mirror executable** — an executable with the same byte size as another (e.g. `Omsi.exe.Backup`); byte size only, not content.
