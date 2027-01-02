# Glossary: OMSI file types

| Metadata | Value |
| :--- | :--- |
| **Domain** | OMSI files (file types, file-name families, keys that name other files) |
| **Scope** | Mesh, texture, scenery, spline, vehicle, script, map, timetable, sound and config types that a reader of an OMSI 2 install meets. One entry per extension or named file family. |
| **Date** | 2026-12-14 (re-checked against the spec pages and the reader crates; first written 2026-11-27) |
| **Status** | 🟡 Draft v2. Written from the spec pages and reports 01 to 04, re-checked on 2026-12-14. Not yet reviewed by the spec owner. |
| **Back to** | [Knowledge hub index](../README.md) |

## How to read this page

- Each entry has a field table in the layout of [strategy §5.1](../strategy.md#51-template). Below the table, **Notes** give the detail: what the file looks like, what it holds, what it needs, census figures and open points. Every fact of the earlier bullet layout is kept there.
- **Spec status** is the status the cited spec page gives in its own header. It is not this page's verdict. The **Status** field of an entry is OPTS's own view: 🟢, 🟡, 🔴 or ⚪ as in [strategy §5.2](../strategy.md#52-field-rules).
- **Reader in code** names the crate and module that reads the file. For a stub type, the reader is the crate that the spec's own header names. "None" means a grep of the extension literal in `crates/` found no reader.
- **Census** is the count from [report 01](../reports/01-installation-inventory.md) (scan 2026-11-27, `find` over the whole install, 692,016 files). Where 01 has no count for a name, the entry says so. Counts from other reports or from a spec page are given only when they disagree with 01, and are labelled with their own date. Census counts were not recounted on 2026-12-14.
- **Evidence tags** are those of [the strategy §3.1](../strategy.md#31-evidence-tags). A claim taken from a spec page carries the tag that the spec gives it. Where the spec gives no tag, the claim is marked ❓ with a Q-ID. Q-IDs in the `Q-KB` series are new in this page; they are listed at the end.
- **[M: Txx]** is a mutation result as the spec cites it. Every such tag is subject to [OPTS-098](../../planning/issues/tasks/OPTS-098-evidence-legend-and-mutation-test-statements.md): some spec headers say no mutation test was run, and the test records are not yet traceable from the repository. Treat [M] as a citation, not a verified result.
- **Homonyms** carry a "Not to be confused with" line.

## Index

| Entry | Kind | Census (01) | Spec status | Reader in code |
| :--- | :--- | ---: | :--- | :--- |
| [`.o3d`](#o3d) | binary mesh | 174,722 | 🟢 | `opts-omsi-binary` |
| [`.x`](#x) | DirectX mesh | 11,113 | 🟢 | `opts-omsi-binary` |
| [`.rdy`](#rdy) | cached terrain mesh | 8,198 | 🟡 (misc-types) | `opts-omsi-rdy` (OPTS-110) |
| [`.dds`](#dds) | texture container | 117,462 | 🟡 | `opts-bevy` (texture load) |
| [`.bmp`](#bmp) | texture and image | 55,126 | 🟡 | `opts-bevy` (texture load) |
| [`.tga`](#tga) | texture with alpha | 21,890 | 🟡 | `opts-bevy` (texture load) |
| [`.png`, `.jpg`, `.jpeg`](#png-jpg-jpeg) | texture containers | 16,017 / 31,067 / 15 | 🟡 | `opts-bevy` (`.png`, `.jpg` only) |
| [`.surf`](#surf) | surface image beside a texture | 1,631 | 🟡 | `opts-road-surf` |
| [`<texture>.cfg`](#texture-cfg) | texture property file | not in 01 | 🟡 | `opts-bevy` (3 keywords) |
| [`.rra`](#rra) | BMP beside textures | 74 | 🟡 (misc-types) | `opts-omsi-rra` (OPTS-111) |
| [`.itx`](#itx) | remote texture list | 10 | 🟡 draft | `opts-omsi-itx` (OPTS-120) |
| [`.ipr`](#ipr) | date record for `.itx` | 10 | 🟡 draft | `opts-omsi-ipr` (OPTS-121) |
| [`.sco`](#sco) | scenery object | 61,094 | 🟢 | `opts-omsi-scenery` |
| [`.sli`](#sli) | spline profile | 16,878 | 🟢 | `opts-omsi-scenery` |
| [`.sichtbar`, `.unsichtbar`](#sichtbar) | visibility twins of `.sli` | 3 / 3 | 🟡 draft | `opts-omsi-sichtbar` (OPTS-123) |
| [`.xsli`](#xsli) | spline-editor project | 5 | 🟡 draft | `opts-omsi-xsli` (OPTS-119) |
| [Backup copies](#backup-copies) | `.bu`, `.bak` and others | 1,378 (`.bu`) and others | mention only | none |
| [`.bus`](#bus) | vehicle definition | 1,497 | 🟢 | `opts-omsi-vehicles` |
| [`.ovh`](#ovh) | non-player vehicle definition | 1,265 | 🟡 (misc-types) | no own parser (`opts-omsi-ailist` names it) |
| [`.hof`](#hof) | bus operating data | 626 | 🟢 | `opts-omsi-vehicles` |
| [`model.cfg`](#model-cfg) | vehicle rendering manifest | in `.cfg` total | 🟢 | `opts-omsi-vehicles` |
| [`paths.cfg`](#paths-cfg) | passenger path graph | in `.cfg` total | 🟢 | `opts-omsi-vehicles` |
| [`passengercabin.cfg`](#passengercabin-cfg) | passenger cabin layout | in `.cfg` total | 🟢 | `opts-omsi-vehicles` |
| [`sound.cfg`](#sound-cfg) | vehicle sound rules | in `.cfg` total | 🟢 | `opts-omsi-sound` |
| [`.hum`](#hum) | pedestrian and driver profile | 61 | 🟢 | `opts-omsi-text` |
| [`.org`](#org) | fleet number and plate pools | 399 | 🟢 | `opts-omsi-text` |
| [`.zug`](#zug) | train consist | 268 | 🟢 | `opts-omsi-scenery` |
| [`.cti`](#cti) | repaint preset | 3,361 | 🟡 | `opts-omsi-text`, `opts-repaints` |
| [`.off`](#off) | switched-off `.cti` | 7 | 🟡 draft | `opts-omsi-off` (OPTS-118) |
| [`.rpc`](#rpc) | repaint template set | 143 | 🟡 (repaints) | none |
| [`.ocu`](#ocu) | vehicle-use rules per line | 9 | 🟡 (misc-types) | `opts-omsi-ocu` (OPTS-112) |
| [`.amf`](#amf) | add-on manifest | 43 | 🟡 (misc-types) | `opts-omsi-amf` (OPTS-113) |
| [`.map`](#map) | map tile | 18,309 | 🟡 | `opts-omsi-map` |
| [`.terrain`](#terrain) | tile height grid | 14,974 | 🟡 | `opts-omsi-map` |
| [`.water`](#water) | tile water level | 1,971 | 🟡 | `opts-omsi-map` |
| [`.prt`](#prt) | tile used-object list | 16,071 | 🟡 | none (literal) |
| [`.hole`](#hole) | terrain-hole outline | 260 | 🟡 | none (literal) |
| [`global.cfg`](#global-cfg) | map manifest | 47 maps | 🟡 | `opts-omsi-map` |
| [`.osn`](#osn) | saved situation | 79 | 🟡 | `opts-omsi-map` |
| [`ailists.cfg`](#ailists-cfg) | AI vehicle groups | 151 | 🟢 | `opts-omsi-map`, `opts-omsi-ailist` |
| [`unsched_vehgroups.txt`, `unsched_trafficdens.txt`](#unsched) | unscheduled traffic | not in 01 | 🟢 | `opts-omsi-map` |
| [`parklist_p.txt`, `humans.txt`, `drivers.txt`](#map-lists) | map list files | not in 01 | 🟢 | not traced |
| [`Chrono.cfg`](#chrono-cfg) | dated map overlay | not in 01 | 🟢 | `opts-omsi-map` |
| [`.dsc`](#dsc) | localised description | 943 | 🟡 (environment, global-cfg) | `opts-omsi-weather`, `opts-omsi-map` |
| [`.ttl`](#ttl) | timetable line file | 1,620 | 🟡 | `opts-omsi-timetable` |
| [`.ttp`](#ttp) | timetable trip file | 12,144 | 🟡 | `opts-omsi-timetable` |
| [`.ttr`](#ttr) | timetable track file | 7,232 | 🟡 | `opts-omsi-timetable` |
| [`Busstops.cfg`](#busstops-cfg) | stop list | not in 01 | 🟡 | `opts-omsi-timetable` |
| [`StnLinks.cfg`](#stnlinks-cfg) | station links | not in 01 | 🟡 | `opts-omsi-timetable` |
| [`.otp`](#otp) | ticket pack | 67 | 🟡 | `opts-omsi-text` |
| [Money system](#money) | coin and note packs | 25 folders | 🟢 | `opts-omsi-text` |
| [`.oft`](#oft) | bitmap font definition | 1,062 | 🟡 | `opts-omsi-text` |
| [`.olf`](#olf) | language string table | 42 | 🟡 (misc-types) | `opts-omsi-olf` (OPTS-115) |
| [`.oop`](#oop) | option preset | 75 | 🟡 (misc-types) | `opts-omsi-oop` (OPTS-114) |
| [`.wav`](#wav) | sound sample | 45,618 | 🟡 | `opts-wav` |
| [`.mp3`](#mp3) | compressed sound | 18 | none | none |
| [`.wavx`](#wavx) | odd-extension WAV | 1 | mention only | none |
| [`.osc`](#osc) | vehicle script | 6,200 | 🟢 | `opts-sim` |
| [`*_varlist.txt`, `*_stringvarlist.txt`](#varlist) | variable name lists | in `.txt` total | 🟢 | `opts-omsi-text` |
| [`*_constfile.txt`](#constfile) | constant files | in `.txt` total | 🟢 | `opts-omsi-text` |
| [`program/*.txt`, `callbacklist_*.txt`](#program-lists) | engine vocabulary lists | 10 in `program/`, 32 in `Scripts/` | 🟡 | not traced |
| [`envir.cfg`](#envir-cfg) | sun and sky settings | 1 | 🟡 (partly) | `opts-omsi-text` |
| [`.owt`](#owt) | weather preset | 86 | 🟢 (parsed and used) | `opts-omsi-weather` |
| [`options.cfg`](#options-cfg) | engine options and last state | 1 | 🟡 | none |
| [`keyboard.cfg`, `gamectrler.cfg`](#input-cfg) | key and controller bindings | in `Inputs/` (5 files) | 🟡 | `opts-omsi-text` (keyboard only) |
| [`.kyb`](#kyb) | key name table | 2 | 🟡 draft | `opts-omsi-kyb` (OPTS-117) |
| [`.opl`](#opl) | plug-in variable declaration | 1 | 🟡 | none |
| [`.kennz`](#kennz) | licence-plate records | 2 | 🟡 draft | `opts-omsi-kennz` (OPTS-122) |
| [`.dat`](#dat) | star table | 5 | 🟡 draft | `opts-omsi-dat` (OPTS-124) |
| [`.html`](#html) | tutorial and menu pages | 1,318 | 🟡 draft | `opts-omsi-html` (OPTS-116) |
| [`.cfg` (generic)](#cfg) | hub for `.cfg` sub-types | 22,874 | 🟡 hub | per sub-type |

Files outside this list (executables, archives, PDFs, editor sources, Windows metadata, `.ini`, `.vdf`, `.xml` and others) are listed in [Non-OMSI and unspecified files](#non-omsi-and-unspecified-files). They are not OMSI formats in the spec sense.

---

## Meshes and models

<a id="o3d"></a>

### `.o3d`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | OMSI's native triangle-mesh container, one mesh per file, with vertices, triangles, materials and optional bones. |
| **Spec** | [`binary/o3d.md`](../../src/formats/binary/o3d.md) |
| **Report** | - |
| **Code home** | `crates/opts-omsi-binary/src/formats/o3d/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] [M: T01] [M: T02] [M: T05] ❓ Q-007 |
| **Status** | 🟢 Specified |
| **Open** | Q-007 (name length byte disagrees with name in about 30 files), Q-008 (two files with a different leading signature; analysis stopped by project policy), Q-010 (bone names against `model.cfg`). OPTS-098 (mutation citations). OPTS-099 (mesh base). |
| **Aliases** | - |
| **Not to be confused with** | `.o3d_` (one file, a variant name, not parsed; 01). The mesh-space "Y-up" row in the coordinate glossary is the same fact seen from the engine side. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.x`](#x), [`model.cfg`](#model-cfg), [`.rdy`](#rdy) |

Notes:

- **Purpose.** One file holds one mesh. [H] (spec: `binary/o3d.md`, Overview)
- **Looks like.** Binary, little-endian. A 3, 4 or 8 byte header that depends on the version; the version bytes 1, 3, 4, 5 and 7 occur. [C] (`binary/o3d.md`, General Structure). Embedded strings are single-byte text; the encoding of texture names is open (Q-009). [H]
- **Holds.** A vertex array, a triangle list with a per-triangle material index, a material list (colour parameters and a texture file name), an optional 4×4 matrix and optional per-vertex bone weights. [H] (`binary/o3d.md`). Axes: +X right, +Y up, +Z forward, left-handed. [M: T01] UV origin top-left. [M: T02]. Header flag bit 0 switches face indices to 32 bit. [C][M: T05] Stamp field (v4+) is ignored by the runtime loader. [M: T05]
- **Needs.** Material texture names resolve by the texture rules in [`.dds`](#dds) and [`.bmp`](#bmp). The folder a `[mesh]` path is relative to is unsettled. [`model.cfg`](#model-cfg) says the vehicle `model\` folder; the install resolves 97.4 % of vehicle meshes from the config's own folder and 4.3 % from `model\` [C: 04 row 1, scan 2026-11-27]. Scenery `[mesh]` names resolve 91.8 % from the `model\` sub-folder [C: 04]. Open: [OPTS-099](../../planning/issues/tasks/OPTS-099-model-cfg-mesh-base-rule.md).
- **Spec status and readers.** Spec header 🟢 "structure corpus-verified; field semantics and coordinate space confirmed by mutation testing in OMSI" (spec last changed 2026-11-30). The mutation claims are the cited [M] tags above, subject to OPTS-098. Reader: `crates/opts-omsi-binary/src/formats/o3d/`. The spec's metadata named `opts_core::formats::o3d`; that prose was corrected under OPTS-103. Consumer: `crates/opts-bevy/src/loader.rs:12` still imports `opts_core::formats::o3d` (the facade re-export) [K, checked 2026-12-14].
- **Census.** (census not re-run) 174,722 files, 5.9 GiB [C: 01, 2026-11-27]. The spec's own walk covers 165,750 non-empty files [C: `binary/o3d.md`, date per page]. 02 gives 165,766 from the 2026-10-04 inventory; not used here.
- **Re-check (2026-12-14).** The reader path and the spec header were checked. The loader line moved from `:10` to `:12`. The mutation tags were read as cited, not re-run.

<a id="x"></a>

### `.x`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | Microsoft's DirectX mesh container, used as an alternative to `.o3d` for meshes named in scenery and vehicle configs. |
| **Spec** | [`binary/x.md`](../../src/formats/binary/x.md) |
| **Report** | - |
| **Code home** | `crates/opts-omsi-binary/src/formats/x/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] [M: T10] [M: T11] [M: T12] |
| **Status** | 🟢 Specified |
| **Open** | None blocking in the spec's own table (Q-X01 and Q-X02 closed by [M: T10–T12]). The mutation records are the open point (OPTS-098). |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.o3d`](#o3d), [`.sco`](#sco), [`.bus`](#bus) |

Notes:

- **Purpose.** Used as an alternative to `.o3d` for meshes named in `.sco` and vehicle configs. [H] (`binary/x.md`, Overview)
- **Looks like.** Mostly text: a 16 byte header `xof ` then version (`0303` in 8,129 of 8,145 spec files), format (`txt ` or `bin `), and float size. [C] (`binary/x.md`, Header). CRLF line endings. Binary `.x` files are rare (26 in the spec's count). [C]
- **Holds.** Frames, a frame transform matrix, a mesh with vertices, faces (3 or 4 vertices; quads are triangulated by OMSI [M: T10]), a material list (or a reference to a top-level `Material`) and one texture coordinate per vertex. [H] (`binary/x.md`). OMSI applies `FrameTransformMatrix`, including axis swap and scale. [M: T11]. Material references resolve by name. [M: T12].
- **Needs.** Texture file names from the material list, resolved like the other textures. Keys that name `.x` files: `.sco` `[mesh]`, `[collisionsmesh]` (the spelling that occurs) and `[collision_mesh]`, and vehicle `[mesh]` [C: `binary/x.md`, counts 3,282, 505, 23 and 1,701].
- **Spec status and readers.** Spec header 🟢 "DirectX text structure verified; OMSI runtime behaviours confirmed by mutation testing in OMSI" (OPTS-098 applies to the [M] tags). Reader: `crates/opts-omsi-binary/src/formats/x/`. Mesh loading: `crates/opts-bevy/src/loader.rs:13` imports the `x` module from the facade [K, 2026-12-14].
- **Census.** (census not re-run) 11,113 files [C: 01, 2026-11-27; 01's extension key is lower-cased, so `.X` is included]. The spec gives 8,145 files from the 2026-10-04 inventory. The two counts disagree; 01 is used.

<a id="rdy"></a>

### `.rdy`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | A cached terrain mesh for one map tile, built from the tile's height grid, stored in the `.o3d` layout. |
| **Spec** | [`text/misc-types.md`](../../src/formats/text/misc-types.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-rdy/` (checked by `ls`, 2026-12-31) |
| **Evidence** | [C] [K] ❓ Q-MS07 |
| **Status** | 🟡 Draft |
| **Open** | OPTS-104 (status decision for spec-only types). Q-MS07 (is it regenerated by OMSI when missing?) ❓. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [`.terrain`](#terrain), [`.map`](#map), [`.o3d`](#o3d) |

Notes:

- **Purpose.** A cached terrain mesh for one map tile, built from the tile's height grid. [C] (`text/misc-types.md`, `.rdy` section)
- **Looks like.** An `.o3d`-format file. Header `84 19 07 01` or `84 19 05 01`, with four more bytes in some files. 32-bit face indices. A 61 by 61 vertex grid and 7,200 triangles in the common case. [C] (misc-types). Some caches hold extra vertices where terrain is shaped to spline alignments; 103 of 292 in one map. [C] (misc-types, Correction 2026-10-26).
- **Holds.** Terrain geometry only. Vertices are (x, height, y) in tile metres. [C] (misc-types)
- **Needs.** The tile's `.map.terrain` file with the same base name. The spec says OPTS can rebuild the mesh from `.terrain` instead. [C] (misc-types)
- **Spec status and readers.** Specified in `text/misc-types.md`, which is 🟡. Reader added on 2026-11-29 (OPTS-110): `crates/opts-omsi-rdy` reads the `.rdy` format with `parse(bytes) -> Result<RdyMesh, RdyParseError>` [K]. The OMSI cache name `*.map.terrain_0.rdy` also appears in `crates/opts-terrain-core/src/cut.rs:5` [K].
- **Census.** (census not re-run) 8,198 files [C: 01]. misc-types gives 5,590 for the 2026-10-04 set (not re-run, ❓); 02 uses the same 5,590. OPTS-107 covers the difference.

---

## Textures and images

<a id="dds"></a>

### `.dds`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | DirectX texture container and the main texture format for vehicles, buildings and map ground masks. |
| **Spec** | [`textures.md`](../../src/formats/textures.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-bevy/src/model/texture_load.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [C] [H] [K] [M: T204] ❓ Q-TX08 |
| **Status** | 🟡 Draft |
| **Open** | Q-TX07 (🔴 High, blocks UV-to-origin rules; OPTS-098 for the T02 citation). Q-TX02 (does OMSI sniff content: 924 BMP-in-`.dds` files) and Q-TX04 (non-power-of-two sizes and missing mips). Q-R03 and OPTS-100 (fallback chain, blocks the `.dds` fallback entry). Q-R09 and OPTS-101 (scenery texture names that dangle, 5,274 of 29,961 [C: 04]). |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.bmp`](#bmp), [`.tga`](#tga), [`.o3d`](#o3d), [`<texture>.cfg`](#texture-cfg) |

Notes:

- **Purpose.** DirectX texture container and the main texture format for vehicles, buildings and map ground masks. [C: `textures.md`, Where and what]
- **Looks like.** A public DDS container, compressed, with optional mipmaps. The spec does not restate DDS. A DX10 header variant (9 files) needs a 20 byte extension that D3D9 does not load. ❓ Q-TX08. [C]
- **Holds.** Texture pixels. Image origin is top-left for DDS block formats; bottom-up for BMP and most TGA. [H] (`textures.md`). Mapping that origin to mesh UV is blocked by Q-TX07.
- **Needs.** Names come from material keys: `.o3d` material, `.x` `TextureFilename`, vehicle `[matl_*]`, scenery `[matl]`, spline `[matl]`. Search order in the spec: the object's or vehicle's `texture\` folder, then the global folder. 04 also tests the pack `texture\` folder (Chain B, 82.4 %). Fallback: when a `.bmp` is missing, OMSI loads a `.dds` of the same base name. [M: T204] The spec records T204 as not re-tested, and `textures.md` line 19 says the records are not in the repository; OPTS-098 applies. Other extensions are not part of the fallback in the spec. The code tries `dds`, `bmp`, `tga`, `png`, `jpg` in each folder, then a name search anywhere under the install [K: `crates/opts-bevy/src/model/texture_load.rs:75-93` and the list at `:89`, checked 2026-12-14]. This differs from the spec; see OPTS-100.
- **Spec status and readers.** Spec 🟡 Draft (`textures.md`; header "container usage corpus-verified; rendering semantics unverified"). Lookup: `crates/opts-bevy/src/model/texture_load.rs` [K]. The decoders are named by 02 under `crates/opts-bevy/src/texture/` and were not re-checked here. The spec's metadata names `opts-bevy/src/texture/`, not an OMSI module [K; OPTS-103].
- **Census.** (census not re-run) 117,462 files, 108.4 GiB [C: 01, 2026-11-27]. The spec gives 99,815 (2026-10-04); not used.

<a id="bmp"></a>

### `.bmp`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | An older image format used for textures, bump and light maps, map overviews, font glyph sheets and ticket textures. |
| **Spec** | [`textures.md`](../../src/formats/textures.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-bevy/src/model/texture_load.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [C] [H] [M: T205] |
| **Status** | 🟡 Draft |
| **Open** | Q-TX07 (🔴 High). Q-TX03 (alpha modes, [M: T205] as cited). |
| **Aliases** | - |
| **Not to be confused with** | The `.bmp` in the install root (`Karte.bmp`, `Netzplan.bmp`), which are not OMSI texture data (01 Q-I06). |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.dds`](#dds), [`texture.cfg`](#texture-cfg), [`.rra`](#rra) |

Notes:

- **Purpose.** Used for textures, bump maps, lightmaps (`*.LM.bmp`), map overview images, font glyph sheets and ticket textures. [C] (`textures.md`; `map/tiles.md`; `text/ticketpacks.md`; 01 Fonts/)
- **Looks like.** Standard BMP. Paletted bitmaps are one of the traps the spec lists. [H] (`textures.md`)
- **Holds.** Pixels, which may be alpha-only. [H] (`textures.md`)
- **Needs.** A `<name>.bmp.cfg` beside it may give surface properties ([`texture.cfg`](#texture-cfg)). The `.dds` fallback above applies when it is missing. [M: T204]
- **Spec status and readers.** Spec 🟡 (`textures.md`). Readers as for [`.dds`](#dds). The code's fallback list starts with `dds` and then `bmp` [K: `texture_load.rs:89`, checked 2026-12-14].
- **Census.** (census not re-run) 55,126 files, 40.1 GiB [C: 01, 2026-11-27]. The spec gives 45,575 (2026-10-04); not used.

<a id="tga"></a>

### `.tga`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | A texture format with alpha, used for trees, humans and vehicle parts. |
| **Spec** | [`textures.md`](../../src/formats/textures.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-bevy/src/model/texture_load.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [K] Q-TX07 |
| **Status** | 🟡 Draft |
| **Open** | Q-TX07. The `.tga_berlin` variant (1 file, 16 MiB; 01) is not analysed. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.dds`](#dds), [`.bmp`](#bmp) |

Notes:

- **Purpose.** Textures with alpha, used for trees, humans and vehicle parts. [H] (`textures.md`, table)
- **Looks like.** Standard TGA. Origin is bottom-left in 19,622 files and top-left in 21 (`textures.md`); see Q-TX07. [H]
- **Holds.** Pixels with alpha. [H]
- **Needs.** Same name rules as [`.dds`](#dds). Human models name `.tga` textures [H: `text/humans.md`, overview].
- **Spec status and readers.** Spec 🟡 (`textures.md`). Reader: texture fallback list `crates/opts-bevy/src/model/texture_load.rs:89` [K].
- **Census.** (census not re-run) 21,890 files, 35.5 GiB [C: 01]. Spec: 19,717 (2026-10-04).

<a id="png-jpg-jpeg"></a>

### `.png`, `.jpg`, `.jpeg`

| Field | Value |
| :--- | :--- |
| **Kind** | file-name pattern |
| **Domain** | OMSI files |
| **Definition** | PNG and JPEG image files used as texture sources; JPEG files are mostly photographic textures and repaint sources. |
| **Spec** | [`textures.md`](../../src/formats/textures.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-bevy/src/model/texture_load.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [C] [K] [H] ❓ |
| **Status** | 🟡 Draft |
| **Open** | Whether OMSI loads `.jpeg` (❓, no Q-ID; the spec does not cover it). |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.dds`](#dds), [`.tga`](#tga) |

Notes:

- **Purpose.** Newer add-on sources and photographic textures. [C] (`textures.md`)
- **Looks like.** Standard PNG, JPEG. [C] (the spec's list of containers)
- **Holds.** Pixels. [H]
- **Needs.** Same name rules as [`.dds`](#dds). The code's fallback list includes `png` and `jpg`, and does not include `jpeg` [K: `texture_load.rs:89`, checked 2026-12-14]. Whether OMSI loads `.jpeg` is ❓ (no Q-ID; Q-TX05 in the spec is colour space).
- **Spec status and readers.** Spec 🟡 (`textures.md`). Readers: `texture_load.rs:89` for `png` and `jpg` only [K].
- **Census.** (census not re-run) `.png` 16,017 (9.6 GiB), `.jpg` 31,067 (3.4 GiB), `.jpeg` 15 [C: 01].

<a id="surf"></a>

### `.surf`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | A `.surf` file beside a texture; the spec calls it a BMP image, the code reads it as a height map. |
| **Spec** | [`textures.md`](../../src/formats/textures.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-road-surf/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [C] [K] ❓ Q-KB13 |
| **Status** | 🟡 Draft |
| **Open** | Which description is right, the spec's "BMP image" or the code's height map. ❓ Q-KB13 (new, for the owner). `text/misc-types.md` Q-MS06 already records the red channel as a height map (📚 wiki), so the spec is split. Until that is closed, the spec should not be cited for the meaning. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.dds`](#dds), [`.map`](#map) |

Notes:

- **Purpose.** Disputed. The spec calls it a BMP image beside a texture. The code reads it as a height map beside a texture.
  - Spec: `textures.md` says surface properties come from `*.cfg` / `*.surf` files; `map/tiles.md` says "images beside textures" (1,631 on 2026-11-29); `text/misc-types.md` says "BMP images beside textures" (1,631, with 1,280 earlier) and its Q-MS06 resolves the red channel as a height map (📚).
  - Code: `crates/opts-road-surf/src/lib.rs:1-2` says a street texture may have a `.surf` bitmap beside it (for example `koppstein_1.dds.surf`), whose red channel is a height map [K, checked 2026-12-14]. `crates/opts-world-load/src/road_surf_load.rs:1` decodes it (M-0146) [K].
- **Looks like.** An image file. [C] (spec)
- **Holds.** Per the code: a grey height map, mid-grey is level. [K]
- **Needs.** The texture it sits beside (`<texture>.surf`, same base name). [K: `road_surf_load.rs:12`]
- **Spec status and readers.** Spec 🟡 (`textures.md`, misc-types). Reader: `crates/opts-road-surf` [K].
- **Census.** (census not re-run) 1,631 files, 743.6 MiB [C: 01]. Spec and 02 gave 1,280 and 1,182 for the 2026-10-04 scan: the inventory skips folders that hold 98 more ([report 09](../reports/09-install-count-reconciliation.md)).

<a id="texture-cfg"></a>

### `<texture>.cfg` (texture property file)

| Field | Value |
| :--- | :--- |
| **Kind** | file-name pattern |
| **Domain** | OMSI files |
| **Definition** | A property file beside a texture that gives its surface type, whether it gets wet, and whether terrain maps it. |
| **Spec** | [`text/texture-cfg.md`](../../src/formats/text/texture-cfg.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-bevy/src/texture/cfg_flags.rs` (checked by `ls`, 2026-12-31) |
| **Evidence** | [C] [H] [K] ❓ Q-KB13 |
| **Status** | 🟡 Draft (OPTS reads three keywords; the spec was set to 🟡 on 2026-12-31, down from 🟢) |
| **Open** | The spec's own "no mutation test" note on the page (line 134) is an unrun test, not a result. ❓ Q-KB13. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code (OPTS-103 recheck) |
| **Related** | [`.bmp`](#bmp), [`.dds`](#dds), [`.sli`](#sli) |

Notes:

- **Purpose.** A file that sits beside a texture and gives it behaviour: surface type (for tyre sound, grip), whether it gets wet, whether terrain maps it. [C] (`text/texture-cfg.md`, Overview)
- **Looks like.** Keyword text. A `[keyword]` on its own line, parameters on following lines. Keyword sets: `[surface]` alone in 4,623 files; `[moisture]` with `[surface]` in 2,574 files, and so on. [C] (texture-cfg.md, General Structure). Encoding UTF-8 or ASCII. [C]
- **Holds.** `[surface]` surface-type number; `[moisture]`, `[puddles]`, `[terrainmapping]`. [C] `[terrainmapping]` has no reader in `crates/` (grep, 2026-12-31).
- **Needs.** A name built from the texture file name plus `.cfg`, for example `str_asphdrk.bmp.cfg`. Found in the `Texture` folder and in the `texture` sub-folder of objects and splines. A few carry the `.sli` extension. [H] (texture-cfg.md; `sco-sli-audit.md`)
- **Spec status and readers.** Spec header 🟡 Draft since 2026-12-31 (it was 🟢 "Specified"; the page gives the reason). The spec's metadata names `opts-bevy` (`src/texture/cfg_flags.rs`), not an OMSI module. The reader is `crates/opts-bevy/src/texture/cfg_flags.rs` (`TextureFlags`); it reads three keywords, `[moisture]`, `[puddles]` and `[surface]`, and ignores indented lines [K; 02 mismatch 2; OPTS-103]. Spec and code now both say 🟡; the gap that remains is `[terrainmapping]`.
- **Census.** (census not re-run) 12,000 files: `*.bmp.cfg` 7,071, `*.dds.cfg` 4,696, others. [C: spec, date per page 2026-10-07]. Not separately counted in 01; 01's `.cfg` total is 22,874 and includes these.

<a id="rra"></a>

### `.rra`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | A file beside textures in three families (bitmap, keyword text, OLE2); its purpose is not established. |
| **Spec** | [`text/misc-types.md`](../../src/formats/text/misc-types.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-rra/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [K] ❓ Q-KB13 |
| **Status** | 🟡 Draft |
| **Open** | OPTS-104 (status decision for spec-only types). Q-MS06 (purpose; the `.surf` part is resolved). Q-KB13. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.bmp`](#bmp), [`.surf`](#surf) |

Notes:

- **Purpose.** Not known: the spec gives the three families and no purpose (Q-MS06). [H] (`text/misc-types.md`, Image and authoring files; 02 says purpose unknown)
- **Looks like.** Three families, told apart by the first bytes: 37 Windows bitmaps, 33 keyword-text files (UTF-8, CRLF) and OLE2 files (`text/misc-types.md`, Image and authoring files) [C]. Purpose ❓ (Q-MS06).
- **Holds.** ❓ Unknown.
- **Needs.** ❓ Unknown.
- **Spec status and readers.** Spec: in misc-types 🟡; the header records "`.rra` 2026-11-29: three families, reader in `opts-omsi-rra`". Reader added on 2026-11-29 (OPTS-111): `crates/opts-omsi-rra` with `parse(bytes) -> Result<RraFile, RraError>` [K].
- **Census.** (census not re-run) 74 files, 8.2 MiB [C: 01]. misc-types and 02 give 36 as an earlier count (date not stated).

<a id="itx"></a>

### `.itx`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | A list of remote texture URLs and the local paths where each is saved, relative to the install root. |
| **Spec** | [`itx.md`](../../src/formats/itx.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-itx/` (checked by `ls`, 2026-12-31) |
| **Evidence** | [H] [C] [K] ❓ Q-KB01 |
| **Status** | 🟡 Draft |
| **Open** | Q-KB01 (who reads it: OMSI, an add-on installer or a community tool). Q-01 to Q-05 of the spec page (not blocking). |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [`.ipr`](#ipr), [`.cti`](#cti) |

Notes:

- **Purpose.** A list of remote textures and where they are saved locally. [H] (`itx.md`, Overview). The spec reads it as a texture download list ❓; the purpose as an advertising-texture download is ❓ Q-KB01.
- **Looks like.** Entries separated by a blank line. Each entry is two lines: a URL starting with `http://`, then a local relative path in backslash form. [C] (`itx.md`, General Structure; ASCII, CRLF in every installed file).
- **Holds.** URL and local path pairs. [H]
- **Needs.** Companion [`.ipr`](#ipr) of the same base name (10 of 10 pairs). [C: `itx.md`, 2026-11-29]
- **Spec status and readers.** Spec 🟡 draft (`itx.md`). Reader: `crates/opts-omsi-itx`, `parse(bytes) -> Result<ItxFile, ItxError>` (OPTS-120, 2026-11-29) [K]. The reader rejects `https://` URLs (Q-03).
- **Census.** (census not re-run) 10 files [C: 01] (one in `Texture/PAD-Labs/`). The spec's structure count gives 126 URL entries over the 10 files (2026-11-29), of which one file is empty.

<a id="ipr"></a>

### `.ipr`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | A list of HTTP dates, one per remote texture URL of a `.itx`; the meaning of the dates is unverified. |
| **Spec** | [`ipr.md`](../../src/formats/ipr.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-ipr/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-KB02 |
| **Status** | 🟡 Draft |
| **Open** | Q-KB02. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.itx`](#itx) |

Notes:

- **Purpose.** A record of dates for the URLs in an `.itx`, probably a last-modified record. ❓ Q-KB02. [H] (`ipr.md`)
- **Looks like.** Blank-line-separated records; each line an RFC 1123 date, in GMT. [H] (`ipr.md`, General Structure). The weekday matches the date in all 114 records. [C: 2026-11-29 census]
- **Holds.** Dates. [H]
- **Needs.** The `.itx` of the same base name. Counts match for 8 of 10 pairs; `RUHR_BUS` has one date fewer than its URLs and `Palma` has no dates. [C: `ipr.md`, 2026-11-29]
- **Spec status and readers.** Spec 🟡 draft. Reader: `crates/opts-omsi-ipr`, `parse(bytes) -> Result<IprFile, IprError>` (OPTS-121, 2026-11-29) [K].
- **Census.** (census not re-run) 10 files [C: 01]; 114 date records in the 2026-11-29 census of the spec.

---

## Scenery and splines

<a id="sco"></a>

### `.sco`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | One scenery object (building, tree, lamp, sign, junction or bus stop), the unit that map tiles place. |
| **Spec** | [`text/sco.md`](../../src/formats/text/sco.md) |
| **Report** | reports/01 census; reports/04 resolution table |
| **Code home** | `crates/opts-omsi-scenery/src/formats/scenery/sco.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-SCO-001 |
| **Status** | 🟢 Specified |
| **Open** | Q-SCO-001 (`[matl_alpha]` modes; wiki gives 0 to 2; behaviour untested) ❓. Q-SCO-003 (`[LOD]` direction, provisional) ❓. Q-SCO-005, 006, 008 (partly answered; `[crashmode_pole]` open) ❓. Q-KB14 (the `[mesh]` base rule is in the overview but not in the table). OPTS-101 (scenery texture references dangle). |
| **Aliases** | - |
| **Not to be confused with** | The map-tile `[object]` block, which places a `.sco` in a tile. A `.sco` is the object definition, not the placement. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.sli`](#sli), [`.x`](#x), [`.o3d`](#o3d), [`.osc`](#osc) |

Notes:

- **Purpose.** One scenery object: a building, tree, lamp, traffic sign or light, junction, bus stop or rail switch. It is the unit that map tiles place. [H] (`text/sco.md`, Overview)
- **Looks like.** Keyword text, CP1252 with a few UTF-8 files. Keywords on their own line; parameters on following lines. Geometry state is sequential: a keyword applies to the most recent `[mesh]`. [H] (sco.md, Overview)
- **Holds.** Meshes and materials; collision; AI, pedestrian and rail traffic paths for junctions; traffic-light timing and which paths each light controls; lights, smoke and particles; scripting hooks (`[script]`, `[varnamelist]`, `[constfile]`, `[sound]`); editor metadata. [H] (sco.md)
- **Needs.**
  - `[mesh]`, `[collision_mesh]` name `.o3d` or `.x` files. The overview says these resolve relative to the object's `model\` folder; the `[mesh]` row gives no rule [spec gap; C: 04 row 7]. Install: 91.8 % resolve from `model\` [C: 04].
  - `[matl]` textures: object `texture\`, then the pack `texture\`, then the global `Texture\` (only 169 names resolve there) [C: 04, 82.4 % resolved].
  - `[script]`: `.osc` files in the object folder, 99.6 % resolved [C: 04].
  - `[sound]`: a sound cfg in the object folder, 95.7 % resolved [C: 04].
  - `[splinehelper]` embeds a `.sli` profile [H: sco.md].
- **Spec status and readers.** Spec 🟢 "Specified" (spec last changed 2026-11-29). The spec's metadata now names `opts_omsi_scenery::formats::scenery::sco` (OPTS-103; 02 still records `opts_core`); the parser is `crates/opts-omsi-scenery/src/formats/scenery/sco.rs` [K; OPTS-103].
- **Census.** (census not re-run) 61,094 files [C: 01; the spec gives the same count]. 04 counts 72,879 `[mesh]` references in the scenery pass [C: 04, 2026-11-27].

<a id="sli"></a>

### `.sli`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | A cross-section profile that OMSI extrudes along a spline; roads, rails, fences and bridges are all profiles. |
| **Spec** | [`text/sli.md`](../../src/formats/text/sli.md) |
| **Report** | reports/01 census; reports/04 |
| **Code home** | `crates/opts-omsi-scenery/src/formats/scenery/sli.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-SLI-006 |
| **Status** | 🟢 Specified |
| **Open** | Q-SLI-001 (`[patchwork_chain]` letters), Q-SLI-002 (`[rail_enh]` first value), Q-SLI-003, Q-SLI-005 (`[matl_alpha]` modes, provisional), Q-SLI-006 ❓. |
| **Aliases** | - |
| **Not to be confused with** | Three OMSI-side and editor-side meanings. The **spline** is what the editor lays down. The **profile** (`[profile]`) is the cross-section that the `.sli` supplies. The **path** (`[path]`) is a typed sub-spline that gives lanes for traffic. Strategy §5.4 lists these as homonyms; they are defined on the other domain pages, not here. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.sco`](#sco), [`.sichtbar`](#sichtbar), [`<texture>.cfg`](#texture-cfg) |

Notes:

- **Purpose.** A cross-section profile that OMSI extrudes along a spline. Roads, sidewalks, rails, embankments, fences and bridges are all `.sli` profiles. [H] (`text/sli.md`, Overview)
- **Looks like.** Keyword text, CP1252 with a few UTF-8. sli.md counts (the file base is not stated; 12,382 is its earlier file count) `[profilepnt]` 128,968 times, `[profile]` 55,073, `[texture]` 22,441, `[heightprofile]` 21,984, `[path]` 14,058 [C: sli.md, sample date per page]. Typos `[heightproflile]` and `[heigthprofile]` occur. [C]
- **Holds.** Height profile (`[heightprofile]`), graphical profile (`[profile]`, `[profilepnt]`), textures (`[texture]`, `[matl]`, `[matl_alpha]`), typed paths (`[path]`), rail extras (`[rail_enh]`, `[third_rail]`), terrain-hole profile. [H] (sli.md)
- **Needs.** Textures named by `[texture]` and `[matl]`. The spec says they resolve in the spline's own pack folder (`Splines/<Pack>/texture/`), not the global folder [H: sli.md, Gladbeck example]. Tile `[spline]` entries name `.sli` profiles from the tile root: 96.5 % resolve [C: 04].
- **Spec status and readers.** Spec 🟢 "Specified" (spec last changed 2026-11-29). The spec's metadata now names `opts_omsi_scenery::formats::scenery::sli` (OPTS-103; 02 still records `opts_core`); the parser is `crates/opts-omsi-scenery/src/formats/scenery/sli.rs` [K; OPTS-103].
- **Census.** (census not re-run) 16,878 files, 18.9 MiB [C: 01]. 15,825 of them are under `Splines/` [C: 01].

<a id="sichtbar"></a>

### `.sichtbar`, `.unsichtbar`

| Field | Value |
| :--- | :--- |
| **Kind** | file-name pattern |
| **Domain** | OMSI files |
| **Definition** | A visibility twin of a `.sli` spline; the pair differs in one `[matl_alpha]` line. |
| **Spec** | [`sichtbar.md`](../../src/formats/sichtbar.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-sichtbar/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-KB03 |
| **Status** | 🟡 Draft |
| **Open** | Q-KB03 (what the engine does with the alpha variant) ❓. Q-01 to Q-03 of the spec page (not blocking). |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.sli`](#sli) |

Notes:

- **Purpose.** A visibility twin of a `.sli`. The two variants of a pair differ only in one line, `[matl_alpha]` (0 or 1 in the spec's sample; which value is visible is ❓). [H] (`sichtbar.md`; the one differing line is confirmed on all three pairs)
- **Looks like.** A full `.sli` in keyword-block form with a credit line in `°°…°°` marks, UTF-8 and CRLF. [H] (`sichtbar.md`, Structure)
- **Holds.** Standard `.sli` keywords. [H]
- **Needs.** The plain `<name>.sli` beside it (three pairs under `Sceneryobjects/PAD-Labs/Streets/`). [H]
- **Spec status and readers.** Spec 🟡 draft. Reader: `crates/opts-omsi-sichtbar`, `parse(bytes, Visibility)` (OPTS-123, 2026-11-29) [K]. The reader takes the variant as a `Visibility` argument; how the caller chooses it is not traced.
- **Census.** (census not re-run) 3 `.sichtbar` and 3 `.unsichtbar` [C: 01]. Six files in the 2026-11-29 spec census, three pairs.

<a id="xsli"></a>

### `.xsli`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | An XML spline-editor project that mirrors a `.sli` and adds editor history. |
| **Spec** | [`xsli.md`](../../src/formats/xsli.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-xsli/` (checked by `ls`, 2026-12-31) |
| **Evidence** | [H] [C] [K] ❓ Q-KB04 |
| **Status** | 🟡 Draft |
| **Open** | Q-KB04 (whether OMSI reads it at all). |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [`.sli`](#sli) |

Notes:

- **Purpose.** An XML project file of a spline editor; mirrors a `.sli` with editor bookkeeping. [H] (`xsli.md`)
- **Looks like.** XML, root element `SplineProject`, UTF-8 with CRLF, five files in the install. [H] (`xsli.md`, Structure)
- **Holds.** Height profiles, textures, texture wraps, paths, and editor history. [H]
- **Needs.** The `.sli` it describes, beside it. [H]
- **Spec status and readers.** Spec 🟡 draft. Reader: `crates/opts-omsi-xsli`, `parse(bytes) -> Result<SplineProject, XsliError>` (OPTS-119, 2026-11-29) [K]. The `.sli` reader is not reused.
- **Census.** (census not re-run) 5 files [C: 01].

<a id="backup-copies"></a>

### Backup copies

| Field | Value |
| :--- | :--- |
| **Kind** | file-name pattern |
| **Domain** | OMSI files |
| **Definition** | Editor backup copies of scenery, tiles, timetables, operating data and scripts, which the engine does not read. |
| **Spec** | [`text/misc-types.md`](../../src/formats/text/misc-types.md) |
| **Report** | reports/01 census |
| **Code home** | - |
| **Evidence** | [C] [H] |
| **Status** | ⚪ Not used in code |
| **Open** | None for the engine. OPTS-107 (count). |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec, glossary editor |
| **Related** | [`.sco`](#sco), [`.map`](#map) |

Notes:

- **Purpose.** Editor backups of scenery, tiles, timetables, hofs, varlists and scripts. They are not read by the engine [C: `text/misc-types.md`, Backup copies; 02 A].
- **Looks like.** Copies of an original file under a backup extension. [H] (misc-types, Backup copies)
- **Holds.** The copied content. [H] (misc-types, Backup copies)
- **Needs.** Nothing the engine resolves. [02 §Uncovered types A]
- **Spec status and readers.** Mention only (misc-types). No reader [K, grep of the extension literals, 2026-12-14].
- **Census.** (census not re-run) `.bu` 1,378 (9.1 MiB), `.bak` 226, `.aod` 24, `.maptest` 26, `.backup` 9, `.bkp` 8, `.old` 5, `.neu` 1, `.back` 2 [C: 01]. `.bu` is a copy of `.sco`. The spec and 02 give `.bu` as 1,031 (2026-10-04).

---

## Vehicles

<a id="bus"></a>

### `.bus`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Vehicles and scripts |
| **Definition** | The definition of one vehicle: identity, asset references, script list, cameras, physics, attachments and coupling. |
| **Spec** | [`text/vehicles/bus.md`](../../src/formats/text/vehicles/bus.md) |
| **Report** | reports/01 census; reports/04 resolution table |
| **Code home** | `crates/opts-omsi-vehicles/src/formats/vehicles/bus/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-003 |
| **Status** | 🟢 Specified |
| **Open** | Q-003 (`[couple_back]` second parameter, reopened 2026-10-14) ❓. Q-006 answered: OMSI crashes on a count mismatch; the spec says OPTS logs and proceeds. The code takes the declared count; its warning is unverified [C: 04 row 4]. Q-002 and Q-004 ❓ (page table). |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.hof`](#hof), [`model.cfg`](#model-cfg), [`.ovh`](#ovh), [`.zug`](#zug) |

Notes:

- **Purpose.** Defines one vehicle: identity, asset references, script list, cameras, physics, attachments and coupling. A `.bus` has no geometry, textures or logic. [H] (`text/vehicles/bus.md`, Overview)
- **Looks like.** Keyword text, CP1252 (Q-005 in the page). `[keyword]` on its own line; the closing `]` must be the last character. A count line precedes counted lists. [H] (bus.md)
- **Holds.** `[model]`, `[sound]`, `[sound_ai]`, `[paths]`, `[passengercabin]`, `[script]`, `[varnamelist]`, `[constfile]`, `[number]`, `[registration_list]`, `[mass]`, `[boundingbox]`, `[couple_back]` and others. [H] (bus.md)
- **Needs.** All keys resolve relative to the `.bus`'s folder [C: 04 table]. Resolution rates: `[model]` 99.7 %, `[sound]` 97.7 %, `[script]` 99.99 %, `[varnamelist]` 99.99 %, `[constfile]` 99.9 % [C: 04]. `.bus` does not reference `.hof` files [H: hof.md].
- **Spec status and readers.** Spec 🟢 "Ready for Implementation". Metadata now names `opts_omsi_vehicles::formats::vehicles::bus` (OPTS-103; 02 still records `opts_core`); the parser is `crates/opts-omsi-vehicles/src/formats/vehicles/bus/` [K; OPTS-103].
- **Census.** (census not re-run) 1,497 files, 11.7 MiB [C: 01 census]. 01's content table counts 1,492 files named `.bus`. The 01 figures disagree with each other (OPTS-107). 02 gives 1,485 (2026-10-04).

<a id="ovh"></a>

### `.ovh`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Vehicles and scripts |
| **Definition** | A vehicle definition for AI, rail and air vehicles, with the same grammar as `.bus`. |
| **Spec** | [`text/misc-types.md`](../../src/formats/text/misc-types.md) |
| **Report** | reports/01 census; reports/04 |
| **Code home** | `crates/opts-omsi-ailist/src/legacy.rs` (names `.ovh` vehicle lines; checked by `ls`, 2026-12-31) |
| **Evidence** | [H] [C] [K] ❓ Q-KB13 |
| **Status** | 🟡 Draft |
| **Open** | Whether `.ovh` gets its own parser or shares `.bus` (02 open). ❓ Q-KB13. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, code (grep), glossary editor |
| **Related** | [`.bus`](#bus), [`ailists.cfg`](#ailists-cfg) |

Notes:

- **Purpose.** A vehicle definition for AI, rail, air and other non-player vehicles, with the same grammar as `.bus`. [H] (`text/misc-types.md`, `.ovh`)
- **Looks like.** Keyword text, same grammar as [`.bus`](#bus). [H]
- **Holds.** As `.bus`. [H]
- **Needs.** Named by root-relative lines in [`ailists.cfg`](#ailists-cfg): 1,600 of 1,679 lines resolve across `.bus`, `.ovh` and `.zug` [C: 04]. The code's documentation counts `.bus` and `.ovh` together ("2,752 `.bus`/`.ovh` files") [K: `crates/opts-omsi-vehicles/src/formats/vehicles/bus/extras.rs:27`].
- **Spec status and readers.** Spec: misc-types 🟡. Its parser module is none (spec only); 02 records an `opts_core` name the page no longer has. There is no dedicated parser module; `opts-omsi-ailist` and the world loader handle the names. 02 says the `.bus` path or list and train code reads it; the spec says it should be loaded by the `.bus` parser, not verified in code [02 mismatch 4].
- **Census.** (census not re-run) 1,265 files [C: 01]. misc-types gives 1,061 (inventory 2026-10-04).

<a id="hof"></a>

### `.hof`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Vehicles and scripts |
| **Definition** | The operating data of one bus: destinations, stop names, and route and trip definitions. |
| **Spec** | [`text/vehicles/hof.md`](../../src/formats/text/vehicles/hof.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-vehicles/src/formats/vehicles/hof.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [K] ❓ Q-KB15 |
| **Status** | 🟢 Specified |
| **Open** | Q-KB15 (count). Q-I05 (01). The spec's own rows are closed by the page's ✅ marks (Q-HOF-001 to 003). |
| **Aliases** | - |
| **Not to be confused with** | **Depot** is the facility, or the AI depot group in `ailists.cfg`. **Hof** is the file, a German word for yard or depot (strategy §5.4; `hof.md`, Overview). |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.bus`](#bus), [`ailists.cfg`](#ailists-cfg) |

Notes:

- **Purpose.** One bus model serves many cities by swapping its hof. [H] (`text/vehicles/hof.md`, Overview)
- **Looks like.** Keyword-based text with tab-separated tables, CP1252. [H] (hof.md, metadata row)
- **Holds.** Destination and stop strings for destination displays, roller blinds and IBIS; `[global_strings]` slots; terminus and stop rows. [H] (hof.md). The strings land in string variables (`Matrix_Terminus`, `IBIS_busstop_name`). [H]
- **Needs.** The `.bus` does not reference the hof. The hof declares which vehicles it applies to. [H: hof.md]. A depot line in `ailists.cfg` names a `.hof` (second line of `[aigroup_depot]`, lists.md Q-L01). Whether the game reads the `.hof` folders moved by the install's local scripts is open (01 Q-I05).
- **Spec status and readers.** Spec 🟢. Metadata now names `opts_omsi_vehicles::formats::vehicles::hof` (OPTS-103; 02 still records `opts_core`); the parser is `crates/opts-omsi-vehicles/src/formats/vehicles/hof.rs` [K; OPTS-103].
- **Census.** (census not re-run) 626 files, 49.5 MiB [C: 01]. 02 gives 27,729 from the 2026-10-04 inventory. The two may differ in scope; no report explains the gap. Q-KB15.

<a id="model-cfg"></a>

### `model.cfg`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Vehicles and scripts |
| **Definition** | The rendering manifest of one vehicle: meshes, materials, animations, lights and interactivity. |
| **Spec** | [`text/vehicles/model_cfg.md`](../../src/formats/text/vehicles/model_cfg.md) |
| **Report** | reports/04 resolution table |
| **Code home** | `crates/opts-omsi-vehicles/src/formats/vehicles/model/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-008 |
| **Status** | 🟢 Specified |
| **Open** | Q-R01 (🔴 High; OPTS-099). Q-R02 and OPTS-101 (63 % of `[matl_bumpmap]` names are absent [C: 04]). model_cfg Q-004 (`[matl_item]`), Q-005 (`[light_enh]` line count), Q-008 (`[smoke]` parameters) ❓. |
| **Aliases** | - |
| **Not to be confused with** | The `Model` folder (a vehicle's folder) and the `model\` sub-folder (the path prefix in `[mesh]`). They are different things; the rule above depends on which is meant. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.o3d`](#o3d), [`.x`](#x), [`.bus`](#bus), [`paths.cfg`](#paths-cfg) |

Notes:

- **Purpose.** The rendering manifest of a vehicle: geometry, materials, animations, lights and interactivity. [H] (`text/vehicles/model_cfg.md`, Overview). The page covers the `[model]` variant of `.cfg`. Paths and cabin variants are separate pages.
- **Looks like.** Keyword text, CP1252. A `[mesh]` keyword opens a mesh block; later keywords belong to it until the next `[mesh]` or a state switch. A blank parameter line is an empty value for fixed-count keywords (P-1013). [H] (model_cfg.md)
- **Holds.** Mesh list with `[LOD]` thresholds (camera distance in metres, exclusive bands) and `[newanim]` animation blocks composed hierarchically (M-0017). Material keys `[matl_envmap]`, `[matl_lightmap]`, `[matl_nightmap]`, `[matl_freetex]`, `[matl_bumpmap]`. Lights `[light_enh]`, `[light_enh_2]` (23 lines without a bitmap, 24 with), `[interiorlight]` (8 lines). [C: sco-sli-audit.md and model_cfg Q-006, Q-007]
- **Needs.**
  - `[mesh]` names an `.o3d` or `.x`. The spec says the path is relative to the vehicle's `model\` folder. Install: 97.4 % resolve from the config's own folder, 4.3 % from `model\` [C: 04 row 1]. The code (`crates/opts-mesh-dir/src/lib.rs:1-8`) defaults to the config's folder and takes `model\` when that resolves more meshes [K]. The spec is behind the code. OPTS-099.
  - `[matl_*]` textures resolve in the vehicle's `Texture\` folder: 89 to 97 % except `[matl_bumpmap]` at 36.6 % [C: 04].
  - `[matl_freetex]` names a texture folder and a string variable [H: model_cfg.md].
- **Spec status and readers.** Spec 🟢 "Ready for Implementation". Metadata now names `opts_omsi_vehicles::formats::vehicles::model` (OPTS-103; 02 still records `opts_core`); the parser is `crates/opts-omsi-vehicles/src/formats/vehicles/model/` [K; OPTS-103].
- **Census.** (census not re-run) Not counted separately in 01 (all `.cfg` 22,874). 04 counts 1,493 `.bus` `[model]` references, 1,488 resolve (99.7 %) [C: 04].

<a id="paths-cfg"></a>

### `paths.cfg`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Vehicles and scripts |
| **Definition** | The passenger path graph of one vehicle segment: pathpoints as nodes and pathlinks as edges. |
| **Spec** | [`text/vehicles/paths_cfg.md`](../../src/formats/text/vehicles/paths_cfg.md) |
| **Report** | reports/04 resolution table |
| **Code home** | `crates/opts-omsi-vehicles/src/formats/vehicles/paths.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-KB13 |
| **Status** | 🟢 Specified |
| **Open** | Q-001 and Q-002 are closed in the page. Other rows of the page's table are not restated here. ❓ Q-KB13. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.bus`](#bus), [`passengercabin.cfg`](#passengercabin-cfg), [`model.cfg`](#model-cfg) |

Notes:

- **Purpose.** The passenger path graph for one vehicle segment: pathpoints (nodes) and pathlinks (edges). [H] (`text/vehicles/paths_cfg.md`, Overview)
- **Looks like.** Keyword text. Implicit indexing is used throughout: a pathpoint is referred to by its position. [H] (paths_cfg.md)
- **Holds.** Pathpoints, pathlinks (two-way by default; `[pathlink_oneway]` for one-way links) [C: M-0006, as cited by the page], coordinates in segment-local space. [C: M-0020, as cited]
- **Needs.** Referenced by `.bus` `[paths]` (bus folder rule). 1,351 of 1,357 references resolve (99.6 %) [C: 04]. `passengercabin.cfg` refers to these pathpoints by index.
- **Spec status and readers.** Spec 🟢 "Ready for Implementation". Metadata now names `opts_omsi_vehicles::formats::vehicles::paths` (OPTS-103; 02 still records `opts_core`); parser `crates/opts-omsi-vehicles/src/formats/vehicles/paths.rs` [K; OPTS-103].
- **Census.** (census not re-run) In `.cfg` total only.

<a id="passengercabin-cfg"></a>

### `passengercabin.cfg`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Vehicles and scripts |
| **Definition** | The interior layout of a vehicle as the passenger simulation sees it: seats, standing positions, entries, exits and ticket equipment. |
| **Spec** | [`text/vehicles/passengercabin_cfg.md`](../../src/formats/text/vehicles/passengercabin_cfg.md) |
| **Report** | reports/04 resolution table |
| **Code home** | `crates/opts-omsi-vehicles/src/formats/vehicles/cabin.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [K] |
| **Status** | 🟢 Specified |
| **Open** | The page's table says none is open, but its body (line 214) still calls the `[illumination_interior]` scope an open question; treated as open. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`paths.cfg`](#paths-cfg), [`model.cfg`](#model-cfg) |

Notes:

- **Purpose.** The interior layout of a vehicle as the passenger simulation sees it: seats and standing positions, driver position, entry and exit pathpoints, ticket equipment, links between segments. [H] (`text/vehicles/passengercabin_cfg.md`, Overview)
- **Looks like.** Keyword text. It has no geometry, textures or animation. [H]
- **Holds.** `[passpos]` positions, `[entry]`, `[exit]`, `[stamper]`, `[ticket_sale]`, `[illumination_interior]`; the flag `{noticketsale}`. [H] (page Open Questions, closed rows)
- **Needs.** Pathpoint indices from [`paths.cfg`](#paths-cfg); light indices from [`model.cfg`](#model-cfg) (`[illumination_interior]` takes up to four). [H]
- **Spec status and readers.** Spec 🟢 "Ready for Implementation". Metadata now names `opts_omsi_vehicles::formats::vehicles::cabin` (OPTS-103; 02 still records `opts_core`); parser `crates/opts-omsi-vehicles/src/formats/vehicles/cabin.rs` [K; OPTS-103].
- **Census.** (census not re-run) In `.cfg` total only. 04: 1,357 `.bus` `[passengercabin]` references, 99.6 % resolve [C: 04].

<a id="sound-cfg"></a>

### `sound.cfg`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Vehicles and scripts |
| **Definition** | Every sound a vehicle emits, with the rules for when it plays, where it is heard from, and how its volume and pitch respond. |
| **Spec** | [`text/vehicles/sound_cfg.md`](../../src/formats/text/vehicles/sound_cfg.md) |
| **Report** | reports/04 resolution table |
| **Code home** | `crates/opts-omsi-sound/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-SND-002 |
| **Status** | 🟢 Specified |
| **Open** | Q-SND-002 (optional fifth `[3d]` value) ❓ and Q-SND-003 (`[conditionSingle]` params 2–3) ❓. Q-SND-001 is answered in the spec table (line 2 sample rate, line 5 sensitivity). Q-R04 (whether `Sound\` acts as a base in OMSI, 🟢 Low in 04) ❓. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.wav`](#wav), [`varlist`](#varlist), [`.bus`](#bus) |

Notes:

- **Purpose.** Every sound a vehicle emits, with the rules for when it plays, where it is heard from, and how its volume and pitch respond to simulation state. [H] (`text/vehicles/sound_cfg.md`, Overview)
- **Looks like.** Keyword text. Modifier keywords attach to the most recent `[sound]` or `[loopsound]`. [H] (sound_cfg.md, Order matters)
- **Holds.** `[sound]` (player), `[sound_ai]` (AI), `[loopsound]`, `[volcurve]`, `[conditionSingle]`, `[trigger]`. [H]
- **Needs.** `.wav` names relative to the cfg folder, its `Sound\` sub-folder, or the vehicle's `Sound\`; `..\` reaches shared sounds [H: sound_cfg.md; wav.md]. Float variables bind by name to [`varlist`](#varlist). `[trigger]` listens for the event names scripts raise [H]. Resolution: `[sound]` 97.7 % and `[sound_ai]` 99.1 % of references from a `.bus` [C: 04]. The `.wav` names inside resolve at 98.8 %; three need the vehicle's `Sound\` folder [C: 04].
- **Spec status and readers.** Spec 🟢 "Ready for Implementation". Metadata names the crate root `opts_omsi_sound` (`SoundConfig::parse`); the code has no `sound_cfg` identifier. The reader is the crate `crates/opts-omsi-sound/` [K; 02 mismatch 3].
- **Census.** (census not re-run) In `.cfg` total only.

<a id="hum"></a>

### `.hum`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Vehicles and scripts |
| **Definition** | A pedestrian or driver profile: an anthropometric and kinematic definition that names a model manifest. |
| **Spec** | [`text/humans.md`](../../src/formats/text/humans.md) |
| **Report** | reports/04 (`humans.txt`, `drivers.txt`) |
| **Code home** | `crates/opts-omsi-text/src/formats/humans/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [K] [C] ❓ Q-HUM01 |
| **Status** | 🟢 Specified |
| **Open** | Q-HUM01 (walk-cycle equations, 🟡) and Q-HUM02 (skin weights above four bones) ❓. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`model.cfg`](#model-cfg), [`parklist_p.txt`, `humans.txt`, `drivers.txt`](#map-lists) |

Notes:

- **Purpose.** A pedestrian or driver definition: an anthropometric and kinematic profile. It names a model manifest and does not hold geometry. [H] (`text/humans.md`; code doc `crates/opts-omsi-text/src/formats/humans/mod.rs:3`)
- **Looks like.** Keyword text, CP1252. [H]
- **Holds.** `[model]` (a `model\<name>.cfg`), stature and skeleton proportions, walk parameters. [H]
- **Needs.** `[model]` names a `model.cfg` in the `.hum`'s parent folder. [H: humans.md]. 04: `humans.txt` and `drivers.txt` in map folders name `.hum` files at 100 % [C: 04].
- **Spec status and readers.** Spec 🟢 "Specified & implemented — all 58 corpus files parse" (header). Reader: `crates/opts-omsi-text/src/formats/humans/` [K].
- **Census.** (census not re-run) 61 files [C: 01]. The spec says 58 corpus files parse [C: humans.md, date per page]. The gap is not explained.

<a id="org"></a>

### `.org`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Vehicles and scripts |
| **Definition** | A pool of identifiers, fleet numbers or number plates, that a vehicle draws from when it is created. |
| **Spec** | [`text/org.md`](../../src/formats/text/org.md) |
| **Report** | reports/04 resolution table |
| **Code home** | `crates/opts-omsi-text/src/formats/org/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] |
| **Status** | 🟢 Specified |
| **Open** | Q-ORG04 (`S.L.kennzeichengroesse`) and Q-ORG05 (cross-vehicle uniqueness), both 🟢 Low and not blocking. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.bus`](#bus), [`.ovh`](#ovh) |

Notes:

- **Purpose.** A pool of identifiers that a vehicle draws from when it is created: fleet numbers or number plates. [H] (`text/org.md`, Overview)
- **Looks like.** One identifier per line, no keywords, no comments, CRLF line endings. [H] (org.md, General Structure). Encoding ASCII or UTF-8 (380 of 385), CP1252 (5). [C]
- **Holds.** Identifiers. Each spawned vehicle takes one. [H]
- **Needs.** Named by `.bus` or `.ovh` keys relative to the vehicle's folder: `[number]` (1,103 of 1,109 resolve) and `[registration_list]` (125 of 129) [C: 04].
- **Spec status and readers.** Spec 🟢 (header). Reader: `crates/opts-omsi-text/src/formats/org/` [K].
- **Census.** (census not re-run) 399 files, 1.5 MiB [C: 01]. The spec gives 385 files.

<a id="zug"></a>

### `.zug`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Maps and traffic |
| **Definition** | A train consist: the cars of one train, front to back, each with a vehicle file and an orientation. |
| **Spec** | [`text/zug.md`](../../src/formats/text/zug.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-scenery/src/formats/trains/zug.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] |
| **Status** | 🟢 Specified |
| **Open** | None listed in the page's table. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.bus`](#bus), [`ailists.cfg`](#ailists-cfg) |

Notes:

- **Purpose.** A train consist: the cars of one train, front to back. A `.zug` can also be named as a vehicle in `ailists.cfg`; 53 AI lists do this [C: zug.md]. [H]
- **Looks like.** Pairs of a vehicle file name and a `0` or `1` for orientation. [H: misc-types, `.zug`]. Encoding UTF-8 or ASCII (221 of 223 files in `Trains/`), Windows-1252 (2). [C: zug.md]
- **Holds.** Vehicle file and orientation per car. [H]
- **Needs.** Vehicle files named in it, in `Trains/` (flat folder) or in `Vehicles/` or `Splines/`. [C: zug.md, 2026-10-15 scan: 223, 14, 8]
- **Spec status and readers.** Spec 🟢 "Specified and corpus-checked" (2026-10-15). Reader: `crates/opts-omsi-scenery/src/formats/trains/zug.rs:58` (`TrainFormation::from_zug`) [K, checked 2026-12-14].
- **Census.** (census not re-run) 268 files [C: 01]. The spec's scan gives 245 in three folders (2026-10-15). 02 gives 208 (2026-10-04).

<a id="cti"></a>

### `.cti`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Vehicles and scripts |
| **Definition** | A repaint preset file naming repaint items for one mesh set, each with a texture slot and a texture file. |
| **Spec** | [`text/repaints.md`](../../src/formats/text/repaints.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-text/src/formats/cti.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [K] ❓ Q-RP01 |
| **Status** | 🟡 Draft |
| **Open** | Q-RP01 (what `[CTC]` binds to, 🔴 High), Q-RP02 (default index 0), Q-RP03 (item-name comparison) ❓. "Selection behaviour unverified" (repaints.md status). |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.off`](#off), [`.rpc`](#rpc), [`model.cfg`](#model-cfg) |

Notes:

- **Purpose.** A repaint preset file: named repaints for one mesh set. [H] (`text/repaints.md`; `text/misc-types.md`, `.cti`)
- **Looks like.** `[item]` blocks, each with three lines: the repaint name, the `[CTCTexture]` slot it fills, and the texture file name. [H] (`crates/opts-omsi-text/src/formats/cti.rs:3`; misc-types). Encoding CP1252 or UTF-8 per file.
- **Holds.** Repaint items. [H]
- **Needs.** The folder named by the `[CTC]` hook in the vehicle `model.cfg`, a scenery `.sco` or a human `model.cfg`. The `.cti` files in that folder are merged. Texture file names resolve in that folder's texture set. [H: repaints.md]
- **Spec status and readers.** Spec 🟡 for the chain (repaints.md); `.cti` grammar 🟡 in misc-types. Readers: `crates/opts-omsi-text/src/formats/cti.rs` (the `CtiSetvar` type is at `:22`) and `crates/opts-repaints/src/model.rs:1` [K].
- **Census.** (census not re-run) 3,361 files [C: 01]. misc-types gives 3,152 as an earlier count (date not stated).

<a id="off"></a>

### `.off`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Vehicles and scripts |
| **Definition** | A disabled `.cti` repaint list; the in-file text implies OMSI skips it, which is not tested. |
| **Spec** | [`off.md`](../../src/formats/off.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-off/` (checked by `ls`, 2026-12-31) |
| **Evidence** | [H] [C] [K] ❓ Q-KB05 |
| **Status** | 🟡 Draft |
| **Open** | Q-KB05 (whether OMSI skips a `.off`). Q-04 of the spec page (an indented `[item]` block; not tested). |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [`.cti`](#cti), [`.rpc`](#rpc) |

Notes:

- **Purpose.** A `.cti` file switched off by renaming it to `.off`. The in-file rule says OMSI searches the folder for `*.cti` and merges every `[item]`; a `.off` file would be skipped. [H] for the quoted rule (`off.md`); the skip is inferred ❓ Q-KB05.
- **Looks like.** Exactly the `.cti` grammar, with an optional banner. Seven files in the install, 2 UTF-8 and 5 CP1252; no BOM, no UTF-16. [H] (`off.md`, Installation sample, 2026-11-29)
- **Holds.** Repaint items, as `.cti`. Each `[item]` block is three lines. [H] (`off.md`)
- **Needs.** As `.cti`. The installed werbungen files open with one indented `[item]` block; the reader ignores an indented keyword. [H] (`off.md`, General Structure)
- **Spec status and readers.** Spec 🟡 draft. Reader: `crates/opts-omsi-off`, `parse(bytes) -> Result<OffFile, OffError>` (OPTS-118, 2026-11-29) [K].
- **Census.** (census not re-run) 7 files [C: 01]. The stub gives 5 (earlier census, date not stated).

<a id="rpc"></a>

### `.rpc`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Vehicles and scripts |
| **Definition** | A repaint-tool template set; its layout and its reader are not specified. |
| **Spec** | [`text/repaints.md`](../../src/formats/text/repaints.md) |
| **Report** | reports/01 census |
| **Code home** | - |
| **Evidence** | [H] ❓ Q-KB06 |
| **Status** | ⚪ Not used in code |
| **Open** | Q-KB06. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code (literal grep), glossary editor |
| **Related** | [`.cti`](#cti) |

Notes:

- **Purpose.** A repaint-tool template set. [H] (`text/repaints.md`, `.rpc` templates)
- **Looks like.** Not specified in the spec beyond the list. ❓ Q-KB06.
- **Holds.** ❓ Q-KB06.
- **Needs.** ❓ Q-KB06.
- **Spec status and readers.** Named in `repaints.md` (🟡). No reader (`"rpc"` literal not in `crates/`, checked 2026-12-14) [K].
- **Census.** (census not re-run) 143 files, 59.5 KiB [C: 01]. misc-types gives 143 (142 in Vehicles and SDK only); repaints.md gives 142; the inventory gives 77 (02).

<a id="ocu"></a>

### `.ocu`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Maps and traffic |
| **Definition** | Car-use rules for one map line: which vehicles and tours may run, with dates and preference factors. |
| **Spec** | [`text/misc-types.md`](../../src/formats/text/misc-types.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-ocu/` (checked by `ls`, 2026-12-31) |
| **Evidence** | [H] [C] [K] |
| **Status** | 🟡 Draft |
| **Open** | `[type_tour]` semantics ❓ (misc-types). OPTS-104. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [`ailists.cfg`](#ailists-cfg), [`.ttl`](#ttl) |

Notes:

- **Purpose.** "Car use" rules per map line: which vehicles and tours may run. [H] (`text/misc-types.md`, `.ocu`)
- **Looks like.** Keyword lists ending with `[end]`. Keywords `[valid]`, `[line]`, `[number_tour]`, `[type_tour]`, `[types_prefered]`, `[onlytypes]`. [H] (misc-types)
- **Holds.** Dates, line name, tour and fleet-number rows, preference factor, type lists. [H]
- **Needs.** Lives in `maps/<Map>/car_use/`. [C: 01, 9 files]. Named vehicle files. [H]
- **Spec status and readers.** Spec 🟡 (misc-types). Reader: `crates/opts-omsi-ocu`, `parse(bytes) -> Result<OcuFile, OcuError>` (OPTS-112, 2026-11-29) [K].
- **Census.** (census not re-run) 9 files [C: 01].

<a id="amf"></a>

### `.amf`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | An add-on manifest used by the add-on installer, with identity, required add-ons and file lists. |
| **Spec** | [`text/misc-types.md`](../../src/formats/text/misc-types.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-amf/` (checked by `ls`, 2026-12-31) |
| **Evidence** | [H] [C] [K] |
| **Status** | 🟡 Draft |
| **Open** | OPTS-104. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | - |

Notes:

- **Purpose.** An add-on manifest, used by OMSI's add-on installer, not needed at run time. [H] (misc-types, `.amf`)
- **Looks like.** `KEY=value` header lines (`ID`, `MAJOR`, `MINOR`, `REVISION`, `BETA`), then `[requires]`…`[requires_end]` and `[uninstall]`…`[uninstall_end]` blocks of backslash paths. [H]
- **Holds.** Add-on identity, required add-on IDs, installed file list. [H]
- **Needs.** The install's file list it names. [H]
- **Spec status and readers.** Spec 🟡 (misc-types). The spec's metadata names `opts_core::formats::amf`, which does not exist. Reader: `crates/opts-omsi-amf`, `parse(bytes) -> Result<AmfFile, AmfError>` (OPTS-113, 2026-11-29) [K].
- **Census.** (census not re-run) 43 files [C: 01]. misc-types and 02 give 22 (2026-10-04).

---

## Maps and traffic files

<a id="map"></a>

### `.map`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Maps and traffic |
| **Definition** | One map tile: a square of a map (300 m per the spec, not yet tested), with placed objects, splines and traffic rules. |
| **Spec** | [`map/tiles.md`](../../src/formats/map/tiles.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-map/src/formats/map/tile.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] ❓ Q-M01 |
| **Status** | 🟡 Draft |
| **Open** | Q-M01 (🟢 Low in the page: tile size, cell size, origin; test not cited, so ❓ until the ID is found, OPTS-098). Q-M02 closed in the page; Q-M03 is still open (the page's "Not done" list). Q-M05 (versions 11 to 13; `[version]` with two lines in 655 files) 🟡. The duplicate Q-M08 in `tiles.md` is renumbered: the `.prt` / `.surf` row is now Q-M11 (OPTS-098). Q-G04 (tile existence, in `global-cfg.md`; OPTS-105). |
| **Aliases** | - |
| **Not to be confused with** | **Map** is the whole level, a folder `maps/<Map>/` with 47 instances [C: 01]. `.map` is one tile file inside it. The square is the "Tile" term in the maps glossary. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.terrain`](#terrain), [`.water`](#water), [`.prt`](#prt), [`global.cfg`](#global-cfg) |

Notes:

- **Purpose.** One map tile: a 300 m square of a map, with placed objects, splines and traffic rules. ❓ The 300 m size is stated in the spec but its test is not cited (Q-M01). [H] (`map/tiles.md`, Overview)
- **Looks like.** Text, keyword blocks such as `[object]`, `[spline]`, `[spline_h]`, `[attachObj]`, `[version]`, `[water]` and `[rule]`. Encoding is UTF-16LE with BOM in 13,151 of 13,938 files; the rest UTF-8 or CP1252. [C: tiles.md, spec sample of 13,938]
- **Holds.** Object placements (`[object]` field 1 names a `.sco`), splines (`[spline]` names a `.sli`), attachments, traffic rules and chrono overlay blocks (`[rule]`, `[relabel]`, `[delete]`, whose semantics are resolved in the page). [H]
- **Needs.** `[object]` and `[spline]` paths are root-relative: 512,272 of 512,383 `[object]` references resolve (99.98 %) and 115,188 of 119,370 `[spline]` references (96.5 %) [C: 04, sample of 40 tiles per map]. Companion files: `.terrain`, `.water`, `.prt`, `.LM.bmp`, `.o3d.hole`, `.surf` [H: tiles.md]. The tile must be listed in [`global.cfg`](#global-cfg).
- **Spec status and readers.** Spec 🟡 Draft (`map/tiles.md`; spec last changed 2026-12-05; header "structure corpus-verified; many field meanings unverified"). Parser: `crates/opts-omsi-map/src/formats/map/tile.rs` and `tile/parse.rs` [K].
- **Census.** (census not re-run) 18,309 files [C: 01]. 01's content table counts 18,307 `.map` files under `maps/`. The spec gives 15,118 (2026-11-29) and 13,938 (earlier, not reproduced).

<a id="terrain"></a>

### `.terrain`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Maps and traffic |
| **Definition** | The height grid of one map tile: 60 cells per side, stored in a fixed 14,888-byte binary file. |
| **Spec** | [`map/tiles.md`](../../src/formats/map/tiles.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-map/src/formats/map/terrain.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [C] [H] ❓ Q-M01 |
| **Status** | 🟡 Draft |
| **Open** | Q-M01 (cell size, origin) ❓. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.map`](#map), [`.rdy`](#rdy), [`.water`](#water) |

Notes:

- **Purpose.** The height grid of one tile. [H] (`map/tiles.md`, Overview)
- **Looks like.** Binary, little-endian; every `.map.terrain` file is 14,888 bytes [C: tiles.md, 14,967 files, 2026-11-29]. 60 cells per side. [C: tiles.md]
- **Holds.** Heights. The cell size of 5 m is an inference (Q-M01) ❓.
- **Needs.** The `.map` with the same base name. The `.rdy` cache is derived from it ([`.rdy`](#rdy)).
- **Spec status and readers.** Spec 🟡 (`tiles.md`). Parser: `crates/opts-omsi-map/src/formats/map/terrain.rs` [K].
- **Census.** (census not re-run) 14,974 files, 212.6 MiB [C: 01]. The spec counts 14,967 `.map.terrain` files (2026-11-29, tiles.md); its earlier count of 12,273 (date not stated; 02 gives 12,277) is not reproduced. 01 includes all `.terrain` files; the difference is not explained by the reports.

<a id="water"></a>

### `.water`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Maps and traffic |
| **Definition** | The water level at the four corners of one map tile, stored in a 20-byte binary file. |
| **Spec** | [`map/tiles.md`](../../src/formats/map/tiles.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-map/src/formats/map/water.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [C] [K] ❓ Q-M07 |
| **Status** | 🟡 Draft |
| **Open** | Q-M07 (drawing and interpolation; in-engine check needed) ❓. Q-M08 (the per-map `water.tga`, `water_bump.bmp` and `water_envmap.bmp`, never referenced) ❓. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.map`](#map), [`.terrain`](#terrain) |

Notes:

- **Purpose.** The water level at the four corners of a tile. [H] (`map/tiles.md`)
- **Looks like.** Binary, always 20 bytes. [C: tiles.md, 1,906 files over 40 maps]
- **Holds.** Four water levels. [C]
- **Needs.** The `.map` with the same base name. `[water]` marker in `.map` (1,806 of 1,906 files) [C: tiles.md].
- **Spec status and readers.** Spec 🟡. Parser: `crates/opts-omsi-map/src/formats/map/water.rs` [K].
- **Census.** (census not re-run) 1,971 files, 38.5 KiB [C: 01]. The spec counts 1,906 over 40 maps.

<a id="prt"></a>

### `.prt`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Maps and traffic |
| **Definition** | The used-object list of a map tile, with file stamps; no reader of it is traced in OPTS. |
| **Spec** | [`map/tiles.md`](../../src/formats/map/tiles.md) |
| **Report** | reports/01 census |
| **Code home** | - |
| **Evidence** | [C] [K] ❓ Q-M08 |
| **Status** | ⚪ Not used in code |
| **Open** | Q-M11 in `tiles.md` (purpose: cache or ignorable) 🟢 Low. OPTS-102. |
| **Aliases** | - |
| **Not to be confused with** | `timeline.prt.cfg`, the chrono path cache in each map folder [spec: chrono.md], a different file. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.map`](#map) |

Notes:

- **Purpose.** The used-object list of a tile, with file stamps. [C: `map/tiles.md`, table: 16,060 files, 4,023 empty (2026-11-29)]
- **Looks like.** Text. [C: tiles.md]
- **Holds.** Object names and stamps. [C]
- **Needs.** Unverified. The spec names no reader.
- **Spec status and readers.** Spec 🟡 (`tiles.md`). **No reader**: a grep for `"prt"` in `crates/` finds nothing [K, checked 2026-12-14]. The strategy lists `.prt` as "loader not traced" (strategy §9.2). A literal search cannot show that the loader is absent; OPTS-102 traced it on 2026-11-29: not read by OPTS code (verdict b).
- **Census.** (census not re-run) 16,071 files, 54.3 MiB [C: 01]. The spec gives 16,060 `.map.prt` (2026-11-29; 13,341 earlier), 02 gives 13,344.

<a id="hole"></a>

### `.hole`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Maps and traffic |
| **Definition** | A text cache of the outline of a terrain-hole mesh, stored as `*.o3d.hole` beside an `.o3d`. |
| **Spec** | [`map/tiles.md`](../../src/formats/map/tiles.md) |
| **Report** | reports/01 census |
| **Code home** | - |
| **Evidence** | [C] ❓ Q-KB13 |
| **Status** | ⚪ Not used in code |
| **Open** | OPTS-102. Q-KB13. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code (literal grep), glossary editor |
| **Related** | [`.o3d`](#o3d), [`.map`](#map) |

Notes:

- **Purpose.** Terrain-hole outlines for a mesh. [C: `map/tiles.md`, "`*.o3d.hole` (147)"]
- **Looks like.** Text: a `[date]` line with a Unix timestamp, then `[hole]` with a count N and N coordinate lines (`map/tiles.md`). Whether the coordinates are x, y, z triples is ❓ (Q-KB13).
- **Holds.** The outline of a terrain hole (❓ Q-KB13).
- **Needs.** The `.o3d` with the same name: the spec's extension is `.o3d.hole`, not `.hole` [C: tiles.md].
- **Spec status and readers.** Spec 🟡 (`tiles.md`). No reader (`"hole"` literal not in `crates/`, checked 2026-12-14) [K]. OPTS-102.
- **Census.** (census not re-run) 260 files, 228.5 KiB [C: 01]. The key in 01 is `.hole`. `map/tiles.md` gives 259 and 147 for `*.o3d.hole` (its two passages disagree); 02 gives 147. The two extension keys may cover different sets.

<a id="global-cfg"></a>

### `global.cfg`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Maps and traffic |
| **Definition** | The map manifest: name, description, tile list, ground textures, seasons, traffic density curves and spawn points. |
| **Spec** | [`map/global-cfg.md`](../../src/formats/map/global-cfg.md) |
| **Report** | reports/01 census; reports/04 |
| **Code home** | `crates/opts-omsi-map/src/formats/map/global.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-G01 |
| **Status** | 🟡 Draft |
| **Open** | Q-G01 (🔴 High; meaning of the three `[groundtex]` numbers) ❓. Q-G04 and OPTS-105 (tile count). Q-G06 (UTF-8 accepted). Q-G03, Q-G05 ❓. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.map`](#map), [`.dsc`](#dsc), [`.otp`](#otp), [Money system](#money) |

Notes:

- **Purpose.** The map manifest: name, description, tile list, ground textures, seasons, traffic density curves and spawn points. [H] (`map/global-cfg.md`, Overview)
- **Looks like.** Keyword text, one keyword per line. Encoding: UTF-16LE with BOM in 42 of 46 files; the rest UTF-8, UTF-8 with BOM, or CP1252. [C: global-cfg.md, Encoding section; the spec's own scan]
- **Holds.** `[map] x y file` tile lines; `[moneysystem]`, `[ticketpack]`, `[groundtex]` (name and three numbers); `[mapcam]`, `[entrypoints]`, `[addseason]`, `[worldcoordinates]`. [H] (global-cfg.md)
- **Needs.** `[map]` file names in the map folder, 14,459 of 16,523 resolve (87.5 %) [C: 04; measured 2026-11-29 per the spec's Q-G04]. The spec's count is 11,471 of 16,639 (Q-G04) [C: spec]. `[moneysystem]` and `[ticketpack]` resolve from the install root 46 of 47 [C: 04]. `[groundtex]` resolves 98.4 % [C: 04].
- **Spec status and readers.** Spec 🟡 Draft (`map/global-cfg.md`; header "structure corpus-verified; value meanings partly unverified"). Parser: `crates/opts-omsi-map/src/formats/map/global.rs` [K].
- **Census.** (census not re-run) 47 map folders each hold a `global.cfg` [C: 01]. The spec counts 46 files, including a template (`template/NewMap`).

<a id="osn"></a>

### `.osn`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Maps and traffic |
| **Definition** | A saved situation: the time, camera, and vehicles with their variable values; `laststn.osn` holds the last state. |
| **Spec** | [`map/global-cfg.md`](../../src/formats/map/global-cfg.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-map/src/formats/map/osn.rs` (checked by `ls`, 2026-12-31) |
| **Evidence** | [H] [C] [K] ❓ Q-G07 |
| **Status** | 🟡 Draft |
| **Open** | Q-G07 (`[egopos]`, vehicle `[vars]` ordering) ❓. Q-G08 (start time on a new game) ❓. Q-I02 (`laststn.osn.owt` against `Weather/*.owt`) ❓. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [`.owt`](#owt), [`global.cfg`](#global-cfg) |

Notes:

- **Purpose.** A saved situation: the time, camera, and the vehicles with their variable values. `laststn.osn` is written when OMSI closes, and holds the last state. [H] (global-cfg.md; 01, Install-level files)
- **Looks like.** Text in UTF-16LE with BOM for `laststn.osn` [C: global-cfg.md; 01]. Bracketed sections. [H]
- **Holds.** Name, description, date and time, map, centre tile, camera, vehicle variables. [H] (01, `laststn.osn`)
- **Needs.** A map (`maps\…`) and the vehicles it names. Preview images `*.osn_<a>_<b>.dds` [H: environment.md]. The weather file beside it `*.osn.owt` ([`.owt`](#owt)).
- **Spec status and readers.** Spec 🟡 (`global-cfg.md`, `environment.md`). Parser: `crates/opts-omsi-map/src/formats/map/osn.rs` [K].
- **Census.** (census not re-run) 79 `.osn` files, 5.5 MiB [C: 01]: 29 in `Situations/` and 40 `laststn.osn` in maps; the other 10 are not explained by the reports [C: 01].

<a id="ailists-cfg"></a>

### `ailists.cfg`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Maps and traffic |
| **Definition** | The AI vehicle groups of one map and its depot groups, each naming vehicle files with optional weights. |
| **Spec** | [`map/lists.md`](../../src/formats/map/lists.md) |
| **Report** | reports/01 census; reports/04 Chain A |
| **Code home** | `crates/opts-omsi-map/src/formats/map/lists.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-R06 |
| **Status** | 🟢 Specified |
| **Open** | Q-R06 (do the 79 stale lines skip an entry or the group?) ❓. Q-L02 (how the `_#low` and `_#upd` variants are selected) 🟡. Q-L03 (default weight; ≈100 % share from the wiki, exact default ❓). Q-L07 (legacy `0` and `-1`). |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.ovh`](#ovh), [`.zug`](#zug), [`.hof`](#hof), [`unsched`](#unsched) |

Notes:

- **Purpose.** The AI vehicle groups of one map, and the depot vehicle groups. Each `[aigroup_2]` entry names a vehicle file and may give a weight. [H] (`map/lists.md`; `map/timetables.md`; 04 Chain A)
- **Looks like.** Keyword lines with tab-separated entries. The legacy syntax is `[ailist]` and `[aigroup]`. Encodings are detected per file. [H] (lists.md)
- **Holds.** Groups, vehicle lines, weights, depot groups (`[aigroup_depot]`). [H]
- **Needs.** Vehicle lines are root-relative and name `.bus`, `.ovh` or `.zug` files: 1,600 of 1,679 resolve (95.3 %) [C: 04]. 79 lines name a vehicle folder that exists while the file does not [C: 04; Q-R06]. Variants `ailists_#upd.cfg` and `ailists_#low.cfg` are alternative sets; their selection is open (Q-L02, 🟡).
- **Spec status and readers.** Spec 🟢 (`map/lists.md`). Parser: `crates/opts-omsi-map/src/formats/map/lists.rs` [K] and `crates/opts-omsi-ailist/src/legacy.rs:9` for the legacy syntax [K, checked 2026-12-14].
- **Census.** (census not re-run) 151 files [C: 01 and 04].

<a id="unsched"></a>

### `unsched_vehgroups.txt`, `unsched_trafficdens.txt`

| Field | Value |
| :--- | :--- |
| **Kind** | file-name pattern |
| **Domain** | Maps and traffic |
| **Definition** | Two list files: which AI groups take part in unscheduled traffic, and the day-time density curve per group. |
| **Spec** | [`map/lists.md`](../../src/formats/map/lists.md) |
| **Report** | - |
| **Code home** | `crates/opts-omsi-map/src/formats/map/lists.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [K] ❓ Q-KB08 |
| **Status** | 🟢 Specified |
| **Open** | None blocking. ❓ Q-KB08 for the groups they name, not traced in this pass. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`ailists.cfg`](#ailists-cfg) |

Notes:

- **Purpose.** `unsched_vehgroups.txt`: which AI groups take part in unscheduled traffic. `unsched_trafficdens.txt`: the day-time density curve per group. [H] (`map/lists.md`)
- **Looks like.** Plain text, one group or curve per line. [H]
- **Holds.** Group names and density values. [H]
- **Needs.** The AI group names in `ailists.cfg`. [H]
- **Spec status and readers.** Spec 🟢 (`lists.md`). Parsers: `crates/opts-omsi-map/src/formats/map/lists.rs:107` (`parse_unsched_vehgroups`) and `crates/opts-omsi-map/src/formats/map/lists/density.rs:89` (`parse_unsched_trafficdens`) [K, checked 2026-12-14].
- **Census.** (census not re-run) 30 and 193 files, per the spec's table [C: lists.md; scan date per page]. Not in 01 separately (`.txt` 10,856 in total).

<a id="map-lists"></a>

### `parklist_p.txt`, `humans.txt`, `drivers.txt`

| Field | Value |
| :--- | :--- |
| **Kind** | file-name pattern |
| **Domain** | Maps and traffic |
| **Definition** | Map list files of root-relative paths: parked-vehicle objects, pedestrians and drivers. |
| **Spec** | [`map/lists.md`](../../src/formats/map/lists.md) |
| **Report** | reports/04 resolution table |
| **Code home** | `crates/opts-world-load/src/job.rs` (`parklist_p.txt` only) |
| **Evidence** | [C] [H] ❓ Q-KB08 |
| **Status** | 🟡 Draft |
| **Open** | Q-L06 (is the `.sco` picked uniformly; what are `_1` and `_2`) 🟢 Low. Q-KB08. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec, glossary editor |
| **Related** | [`.sco`](#sco), [`.hum`](#hum) |

Notes:

- **Purpose.** `parklist_p.txt`: the `.sco` objects of a map's parked vehicles. `humans.txt` and `drivers.txt`: the `.hum` files of a map's pedestrians and drivers. [C: 04 table rows; H: lists.md]
- **Looks like.** One path per line. [H] (lists.md)
- **Holds.** Path lines. [H]
- **Needs.** Root-relative paths. `parklist_p.txt`: 625 of 625 `.sco` resolve; `humans.txt`: 692 of 692 and `drivers.txt`: 108 of 108 `.hum` resolve [C: 04].
- **Spec status and readers.** Spec 🟢 (`lists.md`). `parklist_p.txt` is read by `opts-world-load` (`job.rs:120-127`, `parked.rs`; checked 2026-12-14). No reader found for `humans.txt` or `drivers.txt` (❓ Q-KB08), so the entry is 🟡 for the mixed readers.
- **Census.** (census not re-run) Not in 01 separately.

<a id="chrono-cfg"></a>

### `Chrono.cfg`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Maps and traffic |
| **Definition** | A dated overlay on a map: from its start date to its end date it changes timetables, tiles, AI lists and passenger density. |
| **Spec** | [`map/chrono.md`](../../src/formats/map/chrono.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-map/src/formats/chrono/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [C] [K] ❓ Q-CH03 |
| **Status** | 🟢 Specified |
| **Open** | The overlay merge rule is settled by the corpus (Q-CH03, resolved). ❓ The behaviour in OMSI has not been tested (page status). |
| **Aliases** | - |
| **Not to be confused with** | The Rust `chrono` crate. The strategy's one-entry rule (§5.4) applies: this is the OMSI overlay; the crate is not used by the file type. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.dsc`](#dsc), [`global.cfg`](#global-cfg), [`.otp`](#otp) |

Notes:

- **Purpose.** Marks one dated overlay on a map (a chrono entry), stored in `maps/<Map>/Chrono/<NNNN_Name>/`. From its start date to its end date it changes timetables, tiles, AI lists and passenger density. [C: `map/chrono.md`: 18 maps with a `Chrono/` folder, 455 chrono folders (scan of 2026-10-17); not tested in OMSI]
- **Looks like.** Plain cp1252 text: `[startdate]` and `[enddate]` (yyyymmdd), `[name]`, `[description]`…`[end]`, `[deactivate_lines]`, `[ticketpack]` (may repeat), `[moneysystem]`. [C: chrono.md, keyword list]
- **Holds.** The dates, name, description, ticket pack, money system and lines to deactivate. [C]
- **Needs.** `.otp` and money system folders named inside it, and `Chrono_<LANG>.dsc` for the description ([`.dsc`](#dsc)). [H]
- **Spec status and readers.** Spec 🟢 "Implemented — semantics measured on the corpus; not tested in OMSI" (`map/chrono.md`). Parser: `crates/opts-omsi-map/src/formats/chrono/` (`entry/scan.rs:68` reads the `.dsc` suffix) [K].
- **Census.** (census not re-run) Not in 01 separately. 01 lists 18 `.chronoterrrelevant` marker files [C: 01].

<a id="dsc"></a>

### `.dsc`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Maps and traffic |
| **Definition** | A localised description (name and short text) for a map, chrono entry, weather preset or situation, one file per language. |
| **Spec** | [`map/global-cfg.md`](../../src/formats/map/global-cfg.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-weather/src/folder.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] |
| **Status** | 🟡 Draft |
| **Open** | OPTS-102 (2026-11-29) traced it: read for `Weather/*_<LANG>.dsc` and `Chrono_<LANG>.dsc`; not read for `global_<LANG>.dsc` or vehicle `.dsc`. The older "no reader" statements (02 mismatch 8, strategy §9 item 2) are superseded. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`Chrono.cfg`](#chrono-cfg), [`.owt`](#owt), [`global.cfg`](#global-cfg) |

Notes:

- **Purpose.** A localised description: a name and short text for a map, a chrono entry, a weather preset or a situation, in one file per language. [H] (`map/global-cfg.md`, `text/environment.md`)
- **Looks like.** Text, named `<Name>_<LANG>.dsc`. Language codes DEU, ENG, FRA, HUN, POL. [C: 01; 45 files in `Weather/` for 9 presets]
- **Holds.** Name and description. [H]
- **Needs.** A file of the same name for another language, else English, else the name in its `.owt` [K: `crates/opts-omsi-weather/src/folder.rs:72`, checked 2026-12-14].
- **Spec status and readers.** Spec 🟡 (`global-cfg.md`, `environment.md`, `misc-types.md`). Readers (OPTS-102 verdict): `crates/opts-omsi-weather/src/folder.rs:155-171` and `crates/opts-omsi-map/src/formats/chrono/entry/scan.rs:67-68` [K, checked 2026-12-14].
- **Census.** (census not re-run) 943 files, 677.6 KiB [C: 01]. A 935 count attributed to 02 was not found in report 02.

---

## Timetables

<a id="ttl"></a>

### `.ttl`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Maps and traffic |
| **Definition** | A timetable line file: the tours of one line, each a list of runs with a trip file and a start minute. |
| **Spec** | [`text/timetable.md`](../../src/formats/text/timetable.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-timetable/src/line.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [K] ❓ Q-T01 |
| **Status** | 🟡 Draft |
| **Open** | Q-T01 (profile semantics, 🔴 High) ❓. Q-T02 (station indices 0- or 1-based, 🔴 High) ❓. Q-T03 (`[newtour]` third line, `[addtrip]` second line) ❓. |
| **Aliases** | - |
| **Not to be confused with** | The OMSI **Line** is a timetable line. The strategy's Route is the OPTS lane path, not this. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.ttp`](#ttp), [`.ttr`](#ttr), [`Busstops.cfg`](#busstops-cfg) |

Notes:

- **Purpose.** A timetable line file: the tours of one line, each a list of runs, with the trip file and start minute. [H] (`text/timetable.md`, Overview)
- **Looks like.** A banner (`Time Table Line File`, `Created with Omsi Version 2.3.004`, a date), then records. A record is a keyword in brackets, for example `[addtrip]`, followed by parameter lines. [H]
- **Holds.** Line tours and runs. [H]
- **Needs.** `.ttp` trip files named by the line; station ids from `Busstops.cfg`. [H]
- **Spec status and readers.** Spec 🟡 "read from the corpus (46 maps, 2026-10-19)" (`text/timetable.md`); `map/timetables.md` 🟡. Parser: `crates/opts-omsi-timetable/src/line.rs:42` (`parse_line`), read by `load.rs:55` [K, checked 2026-12-14].
- **Census.** (census not re-run) 1,620 files, 25.0 MiB [C: 01].
- **Note.** The OMSI **Line** is a timetable line; the strategy's Route is the OPTS lane path, not this. Q-T01 to Q-T08 are defined in `map/timetables.md`.

<a id="ttp"></a>

### `.ttp`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Maps and traffic |
| **Definition** | A trip template: the stations of a run and its timing profiles; one journey is a run in a tour. |
| **Spec** | [`text/timetable.md`](../../src/formats/text/timetable.md) |
| **Report** | reports/01 census; reports/03 §2 |
| **Code home** | `crates/opts-omsi-timetable/src/trip.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-T01 |
| **Status** | 🟡 Draft |
| **Open** | Q-T01, Q-T02 (🔴 High) ❓. Q-T04 (`[track_entry]` and `[StnLink_entry]`). |
| **Aliases** | - |
| **Not to be confused with** | **Trip** in general speech (one journey). In OMSI the file is a template and the journey is a run. Strategy §5.4: Trip (template), Run (instance), Tour (sequence of runs). |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.ttl`](#ttl), [`Busstops.cfg`](#busstops-cfg) |

Notes:

- **Purpose.** A trip template: the stations of a run and its timing profiles. A trip is a template, not one journey; one journey is a **run** in a line's **tour** (`text/timetable.md`, lines 22–23) [C: 03 §2]. [H]
- **Looks like.** Banner and bracketed records, like `.ttl`. [H]
- **Holds.** Station list and profile times. [H]
- **Needs.** Station ids from `Busstops.cfg`; the `.ttl` that names it. [H]
- **Spec status and readers.** Spec 🟡 (`text/timetable.md`, `map/timetables.md`). Parser: `crates/opts-omsi-timetable/src/trip.rs:51` (`parse_trip`), read by `load.rs:56` [K, checked 2026-12-14].
- **Census.** (census not re-run) 12,144 files, 18.9 MiB [C: 01]. The spec's sample is not counted here.

<a id="ttr"></a>

### `.ttr`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Maps and traffic |
| **Definition** | A track file for rail: track entries; not used by buses. |
| **Spec** | [`text/timetable.md`](../../src/formats/text/timetable.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-timetable/src/track.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [K] ❓ Q-T04 |
| **Status** | 🟡 Draft |
| **Open** | Q-T04 ❓. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.ttl`](#ttl), [`StnLinks.cfg`](#stnlinks-cfg) |

Notes:

- **Purpose.** A track file (rail): track entries. Not used by buses. [H] (`text/timetable.md`)
- **Looks like.** Banner and bracketed records. [H]
- **Holds.** Track entries. [H]
- **Needs.** Line and stop ids. ❓ (not stated in the spec's table)
- **Spec status and readers.** Spec 🟡. Parser: `crates/opts-omsi-timetable/src/track.rs:17` (`parse_track`), read by `load.rs:60` [K, checked 2026-12-14].
- **Census.** (census not re-run) 7,232 files, 93.8 MiB [C: 01].

<a id="busstops-cfg"></a>

### `Busstops.cfg`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Maps and traffic |
| **Definition** | The stop list of a map: station id to stop name, one file per map. |
| **Spec** | [`text/timetable.md`](../../src/formats/text/timetable.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-timetable/src/busstops.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [K] ❓ Q-T08 |
| **Status** | 🟡 Draft |
| **Open** | Q-T08 🟡 ❓. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.ttl`](#ttl), [`.ttp`](#ttp), [`StnLinks.cfg`](#stnlinks-cfg) |

Notes:

- **Purpose.** The stop list of a map: station id to name. One per map. [H] (`text/timetable.md`)
- **Looks like.** Records keyed by station id. [H]
- **Holds.** Station ids and names. [H]
- **Needs.** Referenced by `.ttl` and `.ttp` station ids. The `<ID code>` for bus-stop objects in tiles is resolved through the `.map` format: open (Q-T08). [H]
- **Spec status and readers.** Spec 🟡 (`text/timetable.md`). Parser: `crates/opts-omsi-timetable/src/busstops.rs:25` (`parse_busstops`) [K, checked 2026-12-14].
- **Census.** (census not re-run) Not in 01 separately. The spec says one per map.

<a id="stnlinks-cfg"></a>

### `StnLinks.cfg`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Maps and traffic |
| **Definition** | Station links of a map: from station, to station, length and the path pieces between them. |
| **Spec** | [`text/timetable.md`](../../src/formats/text/timetable.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-timetable/src/stn_links.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [K] ❓ Q-T05 |
| **Status** | 🟡 Draft |
| **Open** | Q-T05 (the four floats) 🟡 ❓. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.ttr`](#ttr), [`Busstops.cfg`](#busstops-cfg) |

Notes:

- **Purpose.** Station links: from station, to station, length and the path pieces between them. [H] (`text/timetable.md`)
- **Looks like.** Records of four floats and ids. [H]
- **Holds.** Links. [H]
- **Needs.** Station ids from `Busstops.cfg`. [H]
- **Spec status and readers.** Spec 🟡. Parser: `crates/opts-omsi-timetable/src/stn_links.rs` [K, checked 2026-12-14].
- **Census.** (census not re-run) The spec gives 46 files, 22 with links (2026-10-19). Not in 01 separately.

---

## Money, tickets, fonts, language

<a id="otp"></a>

### `.otp`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | A ticket pack: the ticket types, prices, ticket meshes and voices for one map and era. |
| **Spec** | [`text/ticketpacks.md`](../../src/formats/text/ticketpacks.md) |
| **Report** | reports/01 census; reports/04 |
| **Code home** | `crates/opts-omsi-text/src/formats/ticketpack/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-TP01 |
| **Status** | 🟡 Draft |
| **Open** | Q-TP01 (how voice numbers are chosen) 🟡, Q-TP02 (27 `.otp` without `[voicepath]`) 🟡, Q-TP03 (`.alt` voices) 🟢. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`global.cfg`](#global-cfg), [`Chrono.cfg`](#chrono-cfg) |

Notes:

- **Purpose.** A ticket pack: the ticket types, prices, ticket meshes and voices for one map and era. [H] (`text/ticketpacks.md`; `text/misc-types.md`, `.otp`)
- **Looks like.** Keyword text: probabilities, `[ticket]`, `[ticket_2]`, `[voicepath]`. Encoding CP1252 or UTF-8. [H]
- **Holds.** Tickets and prices. [H]
- **Needs.** `[voicepath]` names a voice folder at the install root (29 of 29 in the spec) [C: spec]. The map selects the pack with `[ticketpack]` in [`global.cfg`](#global-cfg) (46 of 47 resolve [C: 04]).
- **Spec status and readers.** Spec 🟡 (`ticketpacks.md`; header "layout and vocabulary corpus-verified; event semantics inferred"). Parser: `crates/opts-omsi-text/src/formats/ticketpack/` [K].
- **Census.** (census not re-run) 67 files, 162.7 KiB [C: 01]. misc-types gives 59; `ticketpacks.md` gives 56 (2026-10-04 and other dates).

<a id="money"></a>

### Money system

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI concept |
| **Domain** | OMSI files |
| **Definition** | The currency a map uses: coins and banknotes, each with a value and a 3D model. |
| **Spec** | [`text/money.md`](../../src/formats/text/money.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-text/src/formats/money/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-MN04 |
| **Status** | 🟢 Specified |
| **Open** | Q-MN02 (exact comparison) 🟡. Q-MN03 (values outside 5, 10, 20) 🟢. Q-MN04 (change composition rule) 🟡. These are not in the blocking list. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`global.cfg`](#global-cfg), [`Chrono.cfg`](#chrono-cfg) |

Notes:

- **Purpose.** The currency a map uses: coins and banknotes, each with a value and a 3D model. Passengers pay with them; the driver returns change. [H] (`text/money.md`)
- **Looks like.** Keyword text (`.cfg`) plus `.o3d` models and textures in a folder named for the currency (for example `Gladbeck_Euro`, `DBC_Dollar`). [C: money.md, 55 `.cfg` and 246 `.o3d`]
- **Holds.** Coin and bill values, models. [H]
- **Needs.** `[moneysystem]` in [`global.cfg`](#global-cfg) or in a chrono's `Chrono.cfg`. [H] (money.md)
- **Spec status and readers.** Spec 🟢 "grammar complete; change-making logic ❓" (`text/money.md`). Parser: `crates/opts-omsi-text/src/formats/money/` [K].
- **Census.** (census not re-run) 25 folders in `Money/` [C: 01].

<a id="oft"></a>

### `.oft`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | A bitmap font definition: where each character sits in a bitmap; a font is two bitmaps plus an `.oft`. |
| **Spec** | [`text/fonts.md`](../../src/formats/text/fonts.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-text/src/formats/oft.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-FN02 |
| **Status** | 🟡 Draft |
| **Open** | Q-FN01 (same-named fonts: which one wins), Q-FN02 (which folders are scanned, including add-ons), Q-FN03 (mismatched bitmap sizes). All 🟡 or 🟢 in the page. The registry is inferred ❓. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.bmp`](#bmp) |

Notes:

- **Purpose.** A bitmap font definition: where each character sits in a bitmap. A font is a pair of bitmaps plus an `.oft`. [H] (`text/fonts.md`; `text/misc-types.md`, `.oft`)
- **Looks like.** Keyword text. Encoding CP1252, UTF-8 or UTF-16LE per file. [C]
- **Holds.** Glyph positions and sizes. [H]
- **Needs.** The bitmap glyph sheets beside it (`.bmp`). 01 counts 1,029 `.bmp` glyph sheets in `Fonts/` (about 811 MB) [C: 01].
- **Spec status and readers.** Spec 🟡 (`text/fonts.md`; header "registry behaviour inferred from statistics"). Parser: `crates/opts-omsi-text/src/formats/oft.rs` [K]. `crates/opts-bevy/src/text_texture/files.rs:40` also names `.oft` [K, checked 2026-12-14].
- **Census.** (census not re-run) 1,062 files, 2.5 MiB [C: 01]. 01's `Fonts/` text gives 1,061 `.oft` in the same tree. That is a difference inside 01 (OPTS-107 class).

<a id="olf"></a>

### `.olf`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | A language string table: the UI strings of one language, one key and text per line. |
| **Spec** | [`text/misc-types.md`](../../src/formats/text/misc-types.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-olf/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-I08 |
| **Status** | 🟡 Draft |
| **Open** | Q-I08 (RUH completeness) ❓. OPTS-104. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | - |

Notes:

- **Purpose.** A language string table: the UI strings for one language. [H] (`text/misc-types.md`, `.olf`)
- **Looks like.** Not keyword based. Line 1 is the language code (for example `DEU`). Then one entry per line: a key, a tab, and the text. [H] Encoding: UTF-16LE in 21 files, CP1252 in 14, UTF-8 in 7 [H: misc-types].
- **Holds.** Key and text pairs. [H]
- **Needs.** The language code. Six codes in the install: DEU, ENG, FRA, HUN, POL (8 files each) and RUH (2 files) [C: 01]. Whether the RUH pack is complete is open (Q-I08).
- **Spec status and readers.** Spec 🟡 (misc-types). Reader: `crates/opts-omsi-olf`, `parse(bytes) -> Result<OlfFile, OlfError>` (OPTS-115, 2026-11-29; text decoding in `decode.rs`) [K]. `crates/opts-catalogue/src/extract/refs.rs` classifies it by extension only [K].
- **Census.** (census not re-run) 42 files, 376.8 KiB [C: 01].

<a id="oop"></a>

### `.oop`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | An engine option preset: graphics and performance settings, one keyword per setting. |
| **Spec** | [`text/misc-types.md`](../../src/formats/text/misc-types.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-oop/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] |
| **Status** | 🟡 Draft |
| **Open** | OPTS-104. |
| **Aliases** | - |
| **Not to be confused with** | `options.cfg`, the engine's last-used state ([below](#options-cfg)). |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`options.cfg`](#options-cfg) |

Notes:

- **Purpose.** An engine option preset: graphics and performance profiles, one keyword per setting. [H] (`text/misc-types.md`, `.oop`)
- **Looks like.** Keyword lines under comment banners. Keywords include `[maxFPS]`, `[texture]`, `[shadow_stencil]`. [H]
- **Holds.** Settings. [H]
- **Needs.** Not needed for rendering (misc-types). [H]
- **Spec status and readers.** Spec 🟡 draft (misc-types; "structure evidence [C], counted 2026-11-29"). Reader: `crates/opts-omsi-oop`, `parse(bytes) -> Result<OopFile, OopError>` (OPTS-114; all 75 installed files parse without error) [K].
- **Census.** (census not re-run) 75 files, 115.0 KiB [C: 01], in `option_presets/`.

---

## Sound

<a id="wav"></a>

### `.wav`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | A sound sample in ordinary RIFF/WAVE form; OMSI adds no container of its own. |
| **Spec** | [`wav.md`](../../src/formats/wav.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-wav/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [C] [H] [K] ❓ Q-R04 |
| **Status** | 🟡 Draft |
| **Open** | Q-WAV01 (MPEG in `.wav`, 🟡), Q-WAV02 (stereo `[3d]` spatialisation, 🟡), Q-WAV04 (2,611 unresolved scenery sound references, 🟢), Q-R04 ❓ (`Sound\` as base). Q-WAV05 and Q-WAV06 🟢. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`sound.cfg`](#sound-cfg), [`.mp3`](#mp3), [`.wavx`](#wavx) |

Notes:

- **Purpose.** A sound sample. OMSI's `.wav` files are ordinary RIFF/WAVE; OMSI adds no container of its own. [C: `wav.md`, RIFF walk over the 42,375 files of the spec's scan]
- **Looks like.** Binary RIFF. Variants: mono, stereo, 32-bit float, 8, 16 and 24-bit PCM. Rates from 4 kHz to 96 kHz; lengths up to 9 minutes. [C: wav.md; Q-WAV05]. Truncated `data` chunks occur in 152 files; some RIFF files start with a non-`fmt ` chunk in 79 (Q-WAV03). [C: `wav.md`, checked 2026-12-14]
- **Holds.** Audio samples. Five `ibisplus_abfahrt.wav` files may contain MPEG data (Q-WAV01). [H]
- **Needs.** A sound cfg names the sample: `[sound]` and `[loopsound]` relative to the cfg folder (98.8 % resolve; 3 need the vehicle's `Sound\`) [C: 04]. The spec's wav page lists four bases (cfg folder, its `Sound\`, the vehicle's `Sound\`, and `..\`) [H: wav.md]. The code's `find_sound_file` (`crates/opts-world-load/src/job/lookup/files.rs:68`) tries the cfg folder and then `Sounds\` with the base name only, and never the vehicle's `Sound\` [K, checked 2026-12-14; C: 04 row 3].
- **Spec status and readers.** Spec 🟡 Draft ("container usage corpus-verified; playback semantics unverified", `wav.md`). Readers: `crates/opts-wav/` (the crate, re-exported by the facade) [K], and `find_sound_file` [K].
- **Census.** (census not re-run) 45,618 files, 29.2 GiB [C: 01]. The spec's count is 42,375 (2026-10-04 scan). OPTS-107 class.

<a id="mp3"></a>

### `.mp3`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | An MP3 audio file; whether OMSI loads it at all is unknown. |
| **Spec** | - |
| **Report** | reports/01 census |
| **Code home** | - |
| **Evidence** | [C: 01 extension census] ❓ Q-KB07 |
| **Status** | 🔴 Not specified |
| **Open** | Strategy §8.2 "`.mp3` Does OMSI read `.mp3` at all?" (blocking for an `.mp3` entry). OPTS-102. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, code, glossary editor |
| **Related** | [`.wav`](#wav), [`ticketpacks.md`](../../src/formats/text/ticketpacks.md) |

Notes:

- **Purpose.** Unknown. The install has 18 files; the inventory says they are "referenced like WAV". That is not evidence that OMSI loads them [02 §Uncovered types; strategy §8.2].
- **Looks like.** MP3. [C: [report 01](../reports/01-installation-inventory.md), extension census]
- **Holds.** Audio. ❓ Q-KB07.
- **Needs.** Unknown. ❓. The ticket-pack spec notes a handful of `.mp3` files among the WAVs of some voice folders [H: `text/ticketpacks.md`, line 39]; how they are played is not established.
- **Spec status and readers.** No spec page. No reader: `"mp3"` literal not in `crates/` (checked 2026-12-14) [K]. OPTS-102. Status: 🔴 Not specified.
- **Census.** (census not re-run) 18 files, 627.1 KiB [C: 01].

<a id="wavx"></a>

### `.wavx`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | OMSI files |
| **Definition** | A WAV-format file with an odd extension; its use is unknown. |
| **Spec** | - |
| **Report** | reports/01 census |
| **Code home** | - |
| **Evidence** | [C: 01] ❓ Q-KB07 |
| **Status** | ⚪ Not used in code |
| **Open** | Q-KB07. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec (no section), code (literal grep), glossary editor |
| **Related** | [`.wav`](#wav) |

Notes:

- **Purpose.** Unknown. 01 lists the single file ("see Observations"), but `wav.md` has no Observations section and does not name it. ❓ Q-KB07. [C: 01]
- **Looks like.** Not described beyond the spec's note. ❓
- **Holds.** Audio ❓.
- **Needs.** ❓.
- **Spec status and readers.** No spec section names it. No reader [K, literal grep, checked 2026-12-14].
- **Census.** (census not re-run) 1 file, 258.2 KiB [C: 01].

---

## Scripts and variable lists

<a id="osc"></a>

### `.osc`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Vehicles and scripts |
| **Definition** | Vehicle logic in a stack-based postfix language: engine, brakes, doors, lights, displays and collisions. |
| **Spec** | [`text/vehicles/osc.md`](../../src/formats/text/vehicles/osc.md) |
| **Report** | reports/01 census; reports/04 |
| **Code home** | `crates/opts-sim-script/src/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-OSC-003 |
| **Status** | 🟢 Specified |
| **Open** | Q-OSC-001 (complete operator list), Q-OSC-002 (registers block-local?), Q-OSC-003 (stack effects of the `$` family, open per strategy §8.2 "Q-OSC-003"), Q-OSC-006 (does `$msg` pop its string) 🟡, Q-OSC-007 (does `(T.L.name)` run the vehicle's trigger) 🟡, Q-OSC-008 (`(T.S.name)` unexplained) ⚪, Q-OSC-009 ⚪. Corpus coverage of the parser is not checked here (strategy §8.2). |
| **Aliases** | - |
| **Not to be confused with** | **Event.** In OMSI, an event is a trigger a script raises, `(T.L.name)`. In Rust, `Event` is a Bevy type. The strategy (§5.4) gives two entries. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.sco`](#sco), [`*_varlist.txt`](#varlist), [`*_constfile.txt`](#constfile), [`program/*.txt`](#program-lists) |

Notes:

- **Purpose.** Vehicle logic: engine, gearbox, brakes, doors, lights, IBIS, destination displays, collisions. Written in a small stack-based postfix (RPN) language. [H] (`text/vehicles/osc.md`, Overview)
- **Looks like.** Text, CP1252, CRLF. No variable declaration; no function-call syntax. Every line is an expression that pushes to or pops from an evaluation stack. [H] (osc.md). Scripts own `{init}` and `{frame}` blocks; the main script calls the others through macros.
- **Holds.** Logic per vehicle subsystem. One vehicle has a set of up to a few dozen scripts, one per subsystem: the script set [H: `text/vehicles/script-sets.md`]. Script text is not reproduced here.
- **Needs.** Listed in `.bus` `[script]` (27,640 of 27,642 resolve) and `.sco` `[script]` (2,907 of 2,919) [C: 04]. Each script usually has a `*_varlist.txt` and a `*_constfile.txt` beside it [C: gap-analysis.md, 4,783 `.osc` in 388 vehicles, vehicles only]. Engine names come from the predefined lists ([`program/*.txt`](#program-lists)).
- **Spec status and readers.** Spec 🟢 "Specified" (`osc.md`, corrected 2026-10-16). The metadata names `opts_sim::script`; there is no `opts_core::formats::osc`. Readers: `crates/opts-sim-script/src/` (lexer, compiler, VM) [K: `callbacks.rs`, `compiler.rs`, `inputs.rs`, checked 2026-12-14].
- **Census.** (census not re-run) 6,200 files, 89.0 MiB [C: 01]. 02 and the predefined-variables page give 5,821 (2026-10-04). The two differ (OPTS-107 class).

<a id="varlist"></a>

### `*_varlist.txt`, `*_stringvarlist.txt`

| Field | Value |
| :--- | :--- |
| **Kind** | file-name pattern |
| **Domain** | Vehicles and scripts |
| **Definition** | The names of the float and string variables a vehicle's scripts may use; a name's position gives its index. |
| **Spec** | [`text/vehicles/varnamelist.md`](../../src/formats/text/vehicles/varnamelist.md) |
| **Report** | reports/01 census; reports/04 |
| **Code home** | `crates/opts-omsi-text/src/formats/varlist.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-VNL-001 |
| **Status** | 🟢 Specified |
| **Open** | Q-VNL-001 (are blank lines skipped or unnamed slots?) ❓ "Needs confirmation". |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.osc`](#osc), [`sound.cfg`](#sound-cfg) |

Notes:

- **Purpose.** The names of script variables a vehicle's `.osc` scripts may use. `*_varlist.txt` declares float variables. `*_stringvarlist.txt` declares string variables used by the `$` operators. [H] (`text/vehicles/varnamelist.md`)
- **Looks like.** Plain text, one name per line. The whole trimmed line is the identifier. Windows-1252, CRLF. [H] (varnamelist.md, One name per line)
- **Holds.** Names only; no values or types. Position in the list (ignoring blanks) is the variable index. [H]
- **Needs.** Listed in `.bus` `[varnamelist]` and `[stringvarnamelist]` (30,753 of 30,757 and 6,352 of 6,364 resolve) [C: 04]. Sound and `.sco` files use them too [H: sound_cfg.md; sco.md].
- **Spec status and readers.** Spec 🟢 (`varnamelist.md`). Parser: `crates/opts-omsi-text/src/formats/varlist.rs` [K]. Consumers per 02: `opts-sim`, `opts-repaints`.
- **Census.** (census not re-run) Part of the 10,856 `.txt` files [C: 01]; not split by name.

<a id="constfile"></a>

### `*_constfile.txt`

| Field | Value |
| :--- | :--- |
| **Kind** | file-name pattern |
| **Domain** | Vehicles and scripts |
| **Definition** | Tuning constants and curves for a vehicle's scripts: scripts read them and never write them. |
| **Spec** | [`text/vehicles/const.md`](../../src/formats/text/vehicles/const.md) |
| **Report** | reports/01 census; reports/04 |
| **Code home** | `crates/opts-omsi-text/src/formats/constfile.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [K] ❓ Q-CST-001 |
| **Status** | 🟢 Specified |
| **Open** | Q-CST-001 (curve ends held or extrapolated; held assumed) ❓. Q-CST-002 (override order; last wins assumed) ❓. Q-CST-003 (string constants; none in samples). |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.osc`](#osc), [`.bus`](#bus) |

Notes:

- **Purpose.** Tuning values for a vehicle's scripts: blink timings, bulb wattages, damper curves, gear ratios. Scripts read them and never write them. [H] (`text/vehicles/const.md`)
- **Looks like.** Plain text. Keywords `[const]` (two parameters: a name and a value) and `[newcurve]` (a name, then `[pnt]` lines describing a piecewise-linear curve). Windows-1252, CRLF. [H]
- **Holds.** Scalar constants and curves. [H]
- **Needs.** Listed in `.bus` `[constfile]` (19,510 of 19,530 resolve) [C: 04]; `.sco` `[constfile]` similarly [H: sco.md].
- **Spec status and readers.** Spec 🟢 (`const.md`). Parser: `crates/opts-omsi-text/src/formats/constfile.rs` [K]. 02 records an `opts_core` name for this page; the current page names none (OPTS-103).
- **Census.** (census not re-run) Part of the `.txt` total [C: 01].

<a id="program-lists"></a>

### `program/*.txt`, `callbacklist_*.txt` (engine vocabulary lists)

| Field | Value |
| :--- | :--- |
| **Kind** | file-name pattern |
| **Domain** | Vehicles and scripts |
| **Definition** | Lists of engine vocabulary: the predefined variables per object class, the callback names and short script descriptions. |
| **Spec** | [`text/vehicles/predefined-variables.md`](../../src/formats/text/vehicles/predefined-variables.md) |
| **Report** | reports/01 census |
| **Code home** | - |
| **Evidence** | [H] ❓ Q-PV02 |
| **Status** | ⚪ Not used in code |
| **Open** | Q-PV01 (argument lists of each callback, 🔴 High) ❓. Q-PV02, Q-PV03 ❓. Q-KB12. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec, glossary editor |
| **Related** | [`.osc`](#osc) |

Notes:

- **Purpose.** The lists that name what the engine provides to scripts: predefined variables per object class, callbacks, and a short description of the script code. [H] (`text/vehicles/predefined-variables.md`; `text/vehicles/callbacks.md`)
- **Looks like.** Plain text lists, ASCII or CP1252. [H]
- **Holds.** Variable names and callback names. Meanings are largely inferred (the page's status). ❓ Q-PV02.
- **Needs.** Scripts may use any name listed here without declaring it. Other names must be declared in a varlist. [H]
- **Spec status and readers.** Spec 🟡 (`predefined-variables.md`, "lists complete; meanings largely inferred"; `callbacks.md`, "inferred from call sites"). The spec's location is `program/`. 02 records an `opts_core` name for this page; the current page names none. No reader traced in this pass (checked 2026-12-14), so status is ⚪.
- **Census.** (census not re-run) `program/`: 10 files; `Scripts/`: 32 files, including `callbacklist_*.txt` and `varlist_*.txt` [C: 01]. The spec puts the callback lists in `program/`; 01 puts them in `Scripts/`. The location is not settled (Q-KB12).

---

## Weather, environment and configuration

<a id="envir-cfg"></a>

### `envir.cfg`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Engine and project |
| **Definition** | Environment parameters: the sky texture set by time of day, twilight angles and the colour of the light sources. |
| **Spec** | [`text/environment.md`](../../src/formats/text/environment.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-text/src/formats/envir.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ |
| **Status** | 🟡 Draft (partly parsed) |
| **Open** | The unknown fields named in environment.md ❓. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.owt`](#owt), [`.dsc`](#dsc) |

Notes:

- **Purpose.** Environment parameters: the sky texture set by time of day, twilight angles, and the colour of the three light sources (direct sun, secondary sky light, scattered light). [H] (01, Install-level files)
- **Looks like.** 215 lines of bracketed sections (`[sky_textures]`, `[twilight_start_end]`), German comments, single-byte legacy encoding (not UTF-8). [H] (01)
- **Holds.** Sky and light settings. [H]
- **Needs.** The sky textures it names. ❓ (not traced)
- **Spec status and readers.** Spec header: `.owt`, `clouds.cfg` and `.dsc` are parsed and used; `[groundwet]`, `[precip]` values 3 to 5 and `[press]` are still unknown. Parser: `crates/opts-omsi-text/src/formats/envir.rs` [K].
- **Census.** (census not re-run) 1 file at the install root [C: 01].

<a id="owt"></a>

### `.owt`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Engine and project |
| **Definition** | A weather preset: fog, wind, temperature, pressure, clouds and precipitation. |
| **Spec** | [`text/environment.md`](../../src/formats/text/environment.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-weather/src/parse.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-I02 |
| **Status** | 🟢 Specified |
| **Open** | Q-I02 (`laststn.osn.owt` against `Weather/*.owt`, not blocking) ❓. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`envir.cfg`](#envir-cfg), [`.dsc`](#dsc), [`.osn`](#osn) |

Notes:

- **Purpose.** A weather preset: fog, wind, temperature, pressure, clouds and precipitation. [H] (01; `text/environment.md`)
- **Looks like.** Single-byte text with German characters, bracketed sections. Corrected field readings: `[wind]` is direction then speed; `[temp]` is temperature then dew point; `[fog]` is visibility in metres then fog-layer thickness; `[precip]` starts with the type (0 none, 1 rain, 2 snow). [C: `text/misc-types.md`, `.owt`]
- **Holds.** Weather values. [H]
- **Needs.** `Weather/clouds.cfg` (cloud catalogue) and `Weather/ICAO.txt` (airports) [H: environment.md; 01]. The `.dsc` description for each language [H].
- **Spec status and readers.** Spec ✅ in the page header: parsed and used, with a corpus test over all 84 installed `.owt` (the marker is not the standard one, 02). Reader: `crates/opts-omsi-weather/src/folder.rs:137` (`.ends_with(".owt")`) and `parse.rs` [K, checked 2026-12-14].
- **Census.** (census not re-run) 86 files, 64.0 KiB [C: 01]. 9 are in `Weather/`. misc-types gives 84 and 02 gives 80.

<a id="options-cfg"></a>

### `options.cfg`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Engine and project |
| **Definition** | The engine's options and last-used state, rewritten by the game at run time; OPTS does not read it. |
| **Spec** | [`text/engine-config.md`](../../src/formats/text/engine-config.md) |
| **Report** | reports/01 census |
| **Code home** | - |
| **Evidence** | [H] [K] |
| **Status** | ⚪ Not used in code |
| **Open** | Q-I01 (version) is settled as engine build 2.3.004 in report 06 (`06-omsi-version.md`); the options file itself gives no version. [H] |
| **Aliases** | - |
| **Not to be confused with** | [`.oop`](#oop): option presets, a different file. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`keyboard.cfg`](#input-cfg), [`global.cfg`](#global-cfg) |

Notes:

- **Purpose.** The engine's options and last-used state: last map, last driver profile, last weather station, flags for collisions, wear and ticket selling, font, and an internet radio stream. Rewritten by the game. [H] (01, Install-level files)
- **Looks like.** 151 lines, rewritten by the game [H] (01). Encoding UTF-8 or ASCII per engine-config.md [C: spec].
- **Holds.** The settings above. The radio URL is a personal setting and is not reproduced here. [H]
- **Needs.** The `global.cfg` path of the last map. [H]
- **Spec status and readers.** Spec 🟡 (`engine-config.md`). The page's metadata says `options.cfg` is not yet parsed. The code agrees: `crates/opts-omsi-text/src/formats/engine_config.rs:6` says `options.cfg` is not read [K, checked 2026-12-14].
- **Census.** (census not re-run) 1 file [C: 01]. Last written 2026-11-17 (01).

<a id="input-cfg"></a>

### `keyboard.cfg`, `gamectrler.cfg`

| Field | Value |
| :--- | :--- |
| **Kind** | file-name pattern |
| **Domain** | Engine and project |
| **Definition** | The user's key bindings and controller mappings, binding keys to the trigger names that scripts define. |
| **Spec** | [`text/engine-config.md`](../../src/formats/text/engine-config.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-text/src/formats/engine_config.rs` (checked by `ls`, 2026-12-14) |
| **Evidence** | [C] [H] [K] |
| **Status** | 🟡 Draft (keyboard only) |
| **Open** | None in the page that block the grammar. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`.kyb`](#kyb), [`options.cfg`](#options-cfg), [`.osc`](#osc) |

Notes:

- **Purpose.** The user's key bindings (`keyboard.cfg`, `keyboard_reset.cfg`) and game-controller mappings (`gamectrler.cfg`). They bind keys to the same trigger names scripts define. [C: `text/engine-config.md`; H: 01 (Inputs/)]
- **Looks like.** Keyword text, UTF-8 or ASCII. [C: engine-config.md encoding row]
- **Holds.** Bindings. Machine-specific values are described structurally only. [C]
- **Needs.** Script trigger names. [H: engine-config.md]
- **Spec status and readers.** Spec 🟡 (`engine-config.md`; one field calibrated against the manual). Reader: `KeyboardConfig` (struct at `crates/opts-omsi-text/src/formats/engine_config.rs:56`) with `KeyboardConfig::parse` at `:65` [K, checked 2026-12-14]. `gamectrler.cfg` is not parsed [K: same file, line 6].
- **Census.** (census not re-run) `Inputs/` holds 5 files including `.kyb` [C: 01].

<a id="kyb"></a>

### `.kyb`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Engine and project |
| **Definition** | A key name table: a numeric index to a display name, one file per interface language. |
| **Spec** | [`kyb.md`](../../src/formats/kyb.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-kyb/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-KB11 |
| **Status** | 🟡 Draft |
| **Open** | Q-KB11 (where the key names shown on the controls screen come from) ❓. Q-03 (scan codes or DirectInput; not confirmed) and Q-05 of the spec page. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`keyboard.cfg`](#input-cfg) |

Notes:

- **Purpose.** A key name table: a numeric index to a display name, one file per interface language. [H] (`kyb.md`)
- **Looks like.** 130 lines of `<index><TAB><name>`, CRLF, starting at index 0; indices 0 to 237 with 108 absent. The German file carries the non-ASCII characters (CP1252, not UTF-8). [H] (`kyb.md`, General Structure, 2026-11-29)
- **Holds.** Key names. [H]
- **Needs.** Next to `keyboard.cfg` in `Inputs/`. [H]
- **Spec status and readers.** Spec 🟡 draft (structure confirmed on 2 files). Reader: `crates/opts-omsi-kyb`, `parse(bytes) -> Result<KybFile, KybError>` (OPTS-117, 2026-11-29) [K].
- **Census.** (census not re-run) 2 files, 2.6 KiB [C: 01] (`DEU.kyb`, `ENG.kyb`).

<a id="opl"></a>

### `.opl`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Engine and project |
| **Definition** | A plain-text declaration of the variables a native plug-in adds to the script system. |
| **Spec** | [`text/opl.md`](../../src/formats/text/opl.md) |
| **Report** | reports/01 census |
| **Code home** | - |
| **Evidence** | [H] [C] |
| **Status** | ⚪ Not used in code |
| **Open** | None recorded. This is a single-sample spec. |
| **Aliases** | - |
| **Not to be confused with** | A Bevy **plugin** (strategy §5.4 gives two entries). |
| **Verified** | 2026-12-14, spec, glossary editor |
| **Related** | [`.osc`](#osc) |

Notes:

- **Purpose.** A plain-text declaration of the variables a native plug-in adds to the script system. Next to each plug-in library. [H] (`text/opl.md`)
- **Looks like.** Text, CRLF. [C: opl.md encoding row]
- **Holds.** Variable declarations. [H]
- **Needs.** The plug-in library beside it (`plugins/GPM.dll`, not analysed by project policy, [ADR-0002](../../src/adr/0002-clean-room-policy.md)). [H]
- **Spec status and readers.** Spec 🟡 "single sample". 02 mismatch 5 records an `opts_core` name; the current page names none. No reader: `opl` literal not in `crates/` (checked 2026-12-14) [K].
- **Census.** (census not re-run) 1 file, `plugins/GPM.opl` [C: 01].

<a id="kennz"></a>

### `.kennz`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Vehicles and scripts |
| **Definition** | Licence-plate pattern records for the motorcycle pack `VA_Motorrad_Wien` (two byte-identical copies); the meaning of the fields is not established. |
| **Spec** | [`kennz.md`](../../src/formats/kennz.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-kennz/` (checked by `ls`, 2026-12-31) |
| **Evidence** | [H] [C] [K] ❓ Q-KB09 |
| **Status** | 🟡 Draft |
| **Open** | Q-KB09. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | - |

Notes:

- **Purpose.** Licence-plate records for two motorcycle packs. Purpose of each field ❓ Q-KB09. [H] (`kennz.md`)
- **Looks like.** 13 records in a 206-byte file, constant line length, CR LF; each line starts with a `0x80` marker, then a code field, a brace, a number and a letter code. [H] (`kennz.md`, General Structure, 2026-11-29)
- **Holds.** Plate records. [H]
- **Needs.** Not traced.
- **Spec status and readers.** Spec 🟡 draft (2-file sample, one distinct file). Reader: `crates/opts-omsi-kennz`, `parse(bytes) -> Result<KennzFile, KennzError>` (OPTS-122, 2026-11-29) [K].
- **Census.** (census not re-run) 2 files, 412 bytes [C: 01] (`Vehicles/VA_Motorrad_Wien_1` and `_2`).

<a id="dat"></a>

### `.dat`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Engine and project |
| **Definition** | A table of stars, four tab-separated columns per row; OMSI's own file is `helper/stars.dat`. |
| **Spec** | [`dat.md`](../../src/formats/dat.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-dat/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [C] [H] [K] ❓ Q-KB10 |
| **Status** | 🟡 Draft |
| **Open** | Q-KB10 (the four `.dat` files other than `helper/stars.dat`). Q-01 (brightness column) of the spec page. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | - |

Notes:

- **Purpose.** OMSI's own `.dat` file is `helper/stars.dat` (140,576 bytes). It is a plain text table of **5,079 stars**, one per line, with four tab-separated columns. It lives in OMSI's `helper` folder next to other engine helper data, and is presumably the source of the night-sky star field ❓ (no in-file documentation exists). [H] (`dat.md`, Overview)
- **Looks like.** ASCII only, CRLF line ends (LF also accepted by the reader); 5,079 rows with exactly four fields and no blank lines. [C: `dat.md`, General Structure, 2026-11-30]
- **Holds.** Star positions and magnitudes. ❓ (not described per column in this page): column 1 and 2 read as right ascension and declination in degrees, column 3 as brightness, column 4 as spectral class ❓.
- **Needs.** None stated.
- **Spec status and readers.** Spec 🟡 draft (one OMSI file; field meanings open). Reader: `crates/opts-omsi-dat`, `parse_star_table(&[u8]) -> Result<StarTable, DatError>` (OPTS-124, 2026-11-30) [K].
- **Census.** (census not re-run) 5 files, 494.1 KiB [C: 01]. The stub describes only `helper/stars.dat`. The other four `.dat` files are Java runtime, OMSI-Tools and installer files that share no structure with it (report 01); the reader does not parse them. Q-KB10.

<a id="html"></a>

### `.html`

| Field | Value |
| :--- | :--- |
| **Kind** | format |
| **Domain** | Engine and project |
| **Definition** | Localised tutorial, menu and documentation pages in minimal HTML; the game's use of them is partly unknown. |
| **Spec** | [`html.md`](../../src/formats/html.md) |
| **Report** | reports/01 census |
| **Code home** | `crates/opts-omsi-html/` (checked by `ls`, 2026-12-14) |
| **Evidence** | [H] [C] [K] ❓ Q-02 |
| **Status** | 🟡 Draft |
| **Open** | The run-time choice of tutorial page ❓ (stub). Q-02 of the spec page: what the game reads these pages for. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | - |

Notes:

- **Purpose.** Localised tutorial text, scenario menu texts and documentation pages. [H] (`html.md`)
- **Looks like.** Minimal HTML pages: a head with a content-type meta tag, a small inline style, and one or two sentences in the body. Encoding mixed: UTF-8 (737 files; 288 with a BOM), UTF-16 LE with BOM (291), single-byte (2). [H] (`html.md`, Structure, 2026-11-29 census)
- **Holds.** Text. [H]
- **Needs.** The tutorial number chooses the page at run time (unknown ❓; the stub says so).
- **Spec status and readers.** Spec 🟡 draft; a structural reader (OPTS-116, 2026-11-29): `crates/opts-omsi-html`, `parse(bytes) -> Result<HtmlDocument, HtmlError>` [K]. Nothing tested in OMSI.
- **Census.** (census not re-run) 1,318 files, 2.8 MiB [C: 01], of which 1,160 are in `Tutorials/`. The spec's census gives 1,318 files: 1,160 under `Tutorials/`, 157 under `Addons/`, one readme.

<a id="cfg"></a>

### `.cfg` (generic)

| Field | Value |
| :--- | :--- |
| **Kind** | file-name pattern |
| **Domain** | Engine and project |
| **Definition** | A hub: `.cfg` is a generic configuration extension, and each sub-type has its own grammar and entry. |
| **Spec** | [`text/cfg.md`](../../src/formats/text/cfg.md) |
| **Report** | reports/01 census |
| **Code home** | - |
| **Evidence** | [C] [K] |
| **Status** | ⚪ Not used in code |
| **Open** | Per sub-type; see each entry. |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [`model.cfg`](#model-cfg), [`paths.cfg`](#paths-cfg), [`passengercabin.cfg`](#passengercabin-cfg), [`sound.cfg`](#sound-cfg), [`ailists.cfg`](#ailists-cfg), [`global.cfg`](#global-cfg), [`envir.cfg`](#envir-cfg), [`Chrono.cfg`](#chrono-cfg), [`Busstops.cfg`](#busstops-cfg), [`StnLinks.cfg`](#stnlinks-cfg), [`<texture>.cfg`](#texture-cfg) |

Notes:

- **Purpose.** A hub. `.cfg` is a generic configuration extension used by several subsystems. Each sub-type has its own grammar, and each has its own entry or page. [C: `text/cfg.md`, Hub]
- **Looks like.** Depends on the sub-type. Keyword text is the common form.
- **Holds.** See the sub-type entries: [`model.cfg`](#model-cfg), [`paths.cfg`](#paths-cfg), [`passengercabin.cfg`](#passengercabin-cfg), [`sound.cfg`](#sound-cfg), [`ailists.cfg`](#ailists-cfg), [`global.cfg`](#global-cfg), [`envir.cfg`](#envir-cfg), [`Chrono.cfg`](#chrono-cfg), [`Busstops.cfg`](#busstops-cfg), [`StnLinks.cfg`](#stnlinks-cfg), [`<texture>.cfg`](#texture-cfg), and the money `.cfg`s.
- **Needs.** Per sub-type.
- **Spec status and readers.** Hub (`text/cfg.md`, "Hub / index page for `.cfg` formats"). Readers per sub-type [K, see each entry]. The hub has no code of its own, so its status is ⚪.
- **Census.** (census not re-run) 22,874 files, 185.0 MiB [C: 01]. This number includes every `.cfg` in the install; it is not a count of one type.

---

<a id="non-omsi-and-unspecified-files"></a>

## Non-OMSI and unspecified files

These are present in the install and in 01's census. They are not OMSI file types in the spec sense, and no entry above reads them. Counts are from 01 [C, 2026-11-27]; census not re-run on 2026-12-14.

| Group | Extensions (files) | Note |
| :--- | :--- | :--- |
| Executables and libraries | `.exe` (43), `.dll` (154), `.jar` (13), `.ico` (5) | Not opened (ADR-0002 §1). |
| Archives | `.zip` (57), `.rar` (33), `.7z` (5), `.ace` (2) | Not OMSI data. |
| Documents | `.pdf` (1,760), `.docx` (2), `.xlsx` (21), `.odt` (1), `.md` (43), `.url` (13), `.lnk` (6) | Add-on manuals and timetables are PDFs. 1,657 of the PDFs are under `Addons/`. |
| Authoring-tool files | `.pdn` (838), `.blend` (390), `.psd` (185), `.xcf` (22), `.obj` (20), `.3ds` (8), `.tif` (15), `.mtl` (15), `.psp` (30), `.dpr`, `.dproj` | Editor sources. `.sfk` (35) is a sound-tool peak file. |
| Windows and system | `.ds_store` (33), `Thumbs.db` (1,188, not in the extension census) | Not OMSI data. |
| Install scripts and helpers | `.vdf` (3), `.bat` (8), `.sh` (2), `.cmd` (10) | Steam install scripts and local helper scripts. |
| Registration records | `.ini` (50) | Includes `RegAddons/` (14 records). No reader traced. |
| Holidays and XML | `.xml` (11) | 02: read by `opts-holidays`, a Rust holiday parser; not an OMSI spec type. |
| Logs | `.log` (1), `logfile.txt` at the install root, `GPM-logfile.log` | The engine log is written at each start (01). No spec. |
| Other | `.jsa` (1), `.hgt` (2), `.jxr` (1), `.ttf` (8), `.ai` (1), `.fbx` (1), `.dae` (3), `.gif` (3), `.cpt` (6) | Not analysed. |
| Unknown tails | `.bfc`, `.dof`, `.access`, `.security`, `.certs`, `.libraries`, `.identcache`, and numeric names (`.5`, `.55`, `.59`) | Single files. Not traced. |

---

## Open questions added by this page

These are new Q-IDs from the writing pass. They are not in the strategy's §8.2 table. The owner should ratify them or merge them. Where a stub now has a reader (see the entries), the question about its meaning stays open; the reader only settles the structure.

| ID | Question | Entry | Blocking? |
| :--- | :--- | :--- | :---: |
| Q-KB01 | What is the `.itx` for: advertising-texture downloads, as the stub suggests? | `.itx` | Not blocking |
| Q-KB02 | What do the dates in `.ipr` record: last modified per URL? | `.ipr` | Not blocking |
| Q-KB03 | What does OMSI do with the alpha variant `.sichtbar` and `.unsichtbar`? | `.sichtbar` | Not blocking |
| Q-KB04 | Does OMSI read `.xsli` at all? | `.xsli` | Not blocking |
| Q-KB05 | Does OMSI skip a `.off` file in the `*.cti` search, as the in-file rule implies? | `.off` | Not blocking |
| Q-KB06 | What is in a `.rpc` template set, and which tool reads it? | `.rpc` | Not blocking |
| Q-KB07 | What are `.mp3` and `.wavx` used for; does OMSI load them? (see OPTS-102 for `.mp3`) | `.mp3`, `.wavx` | Blocking for `.mp3` |
| Q-KB08 | Which code reads `humans.txt` and `drivers.txt` (`parklist_p.txt` is read by `opts-world-load`), and which groups do `unsched_*` name? | map lists | Not blocking |
| Q-KB09 | What do the fields of `.kennz` mean? | `.kennz` | Not blocking |
| Q-KB10 | What are the four `.dat` files other than `helper/stars.dat`? | `.dat` | Not blocking |
| Q-KB11 | Where do the key names in `.kyb` come from (the controls screen)? | `.kyb` | Not blocking |
| Q-KB12 | Are the callback and predefined lists in `program/` (spec) or in `Scripts/` (01)? | `program/*.txt` | Not blocking |
| Q-KB13 | Several spec claims carry no evidence tag: `.surf` purpose (BMP or height map), `.hole` contents, `.rra`, `.rpc`, `.ovh` module, `texture-cfg.md` keyword reading. The spec owner should tag them or close them. | several | Not blocking, except `.surf` (see disagreements) |
| Q-KB14 | `sco.md` overview says `[mesh]` resolves relative to `model\`; the `[mesh]` row gives no rule. Which is the spec's rule? | `.sco` | Not blocking; blocks a `.sco` mesh claim |
| Q-KB15 | `.hof` count: 626 (01) against 27,729 (02, 2026-10-04). Which scope is each? | `.hof` | Not blocking; blocks citing any `.hof` count |

---

## Disagreements between spec, code and reports

One line each. Each is recorded here, not resolved by the writer.

1. `.dsc`: 02 (mismatch 8) and strategy §9.2 say there is no reader; `opts-omsi-weather/src/folder.rs:22` and `opts-omsi-map/src/formats/chrono/entry/scan.rs:68` read it.
2. Texture fallback: spec says only `.bmp` falls back to `.dds`; code tries `dds`, `bmp`, `tga`, `png`, `jpg` (`texture_load.rs:89`) and then a name search (OPTS-100).
3. Texture fallback list omits `.jpeg`, which the spec's census lists (15 files).
4. `.surf`: spec says BMP image beside a texture (tiles.md, misc-types); code says grey height map (`opts-road-surf/src/lib.rs:1-2`).
5. `.sco` `[mesh]` base: `sco.md` overview says `model\`; its `[mesh]` row gives no rule; 04 row 7 records the install's `model\` sub-folder rule (91.8 %), not a code rule.
6. Sound base: `wav.md` lists four bases; code tries the cfg folder and `Sounds\` only (04 row 3, OPTS-100 class).
7. `model.cfg` `[mesh]` base: spec says `model\`; install says config folder for 97.4 % (OPTS-099).
8. Tile count: spec 11,471 of 16,639 (Q-G04); scan 14,459 of 16,523 (OPTS-105). `tiles.md` gives 14,967 `.map.terrain` files on 2026-11-29 against 14,974 in 01.
9. `.hof`: 626 (01) against 27,729 (02). No report explains the gap (Q-KB15).
10. `.bus`: 1,497 (01 census) against 1,492 (01 content table) (OPTS-107).
11. `.osc`: 6,200 (01) against 5,821 (02, `predefined-variables.md`). Dates differ.
12. `.wav`: 45,618 (01) against 42,375 (wav.md). Dates differ.
13. `.rdy`: 8,198 (01) against 5,590 (misc-types, 02) (OPTS-107).
14. `.prt`: 16,071 (01) against 13,341 `.map.prt` (tiles.md) and 13,344 (02).
15. `.terrain`: 14,974 (01) against 14,967 `.map.terrain` (tiles.md, 2026-11-29) and 12,273 (tiles.md, earlier count).
16. `.hole`: spec key `.o3d.hole` (147), census key `.hole` (260).
17. `.dat`: 5 files (01) against 1 described in the stub.
18. `.off`: 7 files (01) against 5 (stub, 02).
19. `.oft`: 1,062 (01 census) against 1,061 (01 content, Fonts/).
20. `.zug`: 268 (01), 245 (zug.md scan, 2026-10-15), 208 (02).
21. `.org`: 399 (01) against 385 (org.md).
22. `.cti`: 3,361 (01) against 3,152 (misc-types).
23. `.hum`: 61 (01) against 58 (humans.md, "all 58 corpus files parse").
24. `.sli`: 16,878 (01 census), 15,825 (01 under `Splines/`), 12,382 (sli.md sample).
25. Texture mutation citation: `textures.md` line 19 now says the records are not in the repository (OPTS-098), and T204 (line 52) is marked not re-tested.
26. Mutation Q-ID in `tiles.md`: Q-M01 is tile size there, but the strategy (§8.2) gives Q-M01 as world-space handedness; `Q-M08` was used twice in `tiles.md`; the `.prt` / `.surf` row is now Q-M11 (OPTS-098).
27. Spec-status overstatement: `text/texture-cfg.md` is 🟢 but its reader uses three keywords (02 mismatch 2; OPTS-103). OPTS holds the entry at 🟡.
28. Module names: 02 still records `opts_core` names that the current pages no longer carry (OPTS-103). The names below are the real ones found by grep on 2026-12-14: `opts-omsi-binary` (`o3d`, `x`), `opts-omsi-map` (`tile`, `terrain`, `water`, `global`, `lists`, `chrono`, `osn`), `opts-omsi-vehicles` (`bus`, `hof`, `model`, `paths`, `cabin`), `opts-omsi-scenery` (`sco`, `sli`, `trains::zug`), `opts-omsi-text` (`humans`, `org`, `ticketpack`, `money`, `oft`, `cti`, `constfile`, `varlist`, `envir`, `engine_config`), `opts-omsi-timetable`, `opts-omsi-sound`, `opts-omsi-weather`, `opts-wav`, `opts-road-surf`, `opts-sim` (`script`), `opts-bevy` (`texture`), `opts-repaints`, and the stub readers `opts-omsi-rdy`, `-rra`, `-itx`, `-ipr`, `-sichtbar`, `-xsli`, `-kyb`, `-off`, `-html`, `-ocu`, `-amf`, `-olf`, `-oop`, `-kennz`, `-dat`.
