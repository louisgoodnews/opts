# Glossary: OMSI file types

| Metadata | Value |
| :--- | :--- |
| **Domain** | OMSI files (file types, file-name families, keys that name other files) |
| **Scope** | Mesh, texture, scenery, spline, vehicle, script, map, timetable, sound and config types that a reader of an OMSI 2 install meets. One entry per extension or named file family. |
| **Date** | 2026-11-27 |
| **Status** | 🟡 Draft v1, written from the spec pages and reports 01 to 04. Not yet reviewed by the spec owner. |
| **Back to** | [Knowledge hub index](../README.md) |

## How to read this page

- **Spec status** is the status the cited spec page gives in its own header. It is not this page's verdict.
- **Reader in code** names the crate and module that reads the file, confirmed by grep at commit `b137f417` on 2026-11-27. "None" means a grep of the extension literal in `crates/` found no reader.
- **Census** is the count from [report 01](../reports/01-installation-inventory.md) (scan 2026-11-27, `find` over the whole install, 692,016 files). Where 01 has no count for a name, the entry says so. Counts from other reports or from a spec page are given only when they disagree with 01, and are labelled with their own date.
- **Evidence tags** are those of [the strategy §3.1](../strategy.md#31-evidence-tags). A claim taken from a spec page carries the tag that the spec gives it. Where the spec gives no tag, the claim is marked ❓ with a Q-ID. Q-IDs in the `Q-KB` series are new in this page; they are listed at the end.
- **[M: Txx]** is a mutation result as the spec cites it. Every such tag is subject to [ISS-098](../../dev/issues/ISS-098-evidence-legend-and-mutation-test-statements.md): some spec headers say no mutation test was run, and the test records are not yet traceable from the repository. Treat [M] as a citation, not a verified result.
- **Homonyms** carry a "Not to be confused with" line.
- Each entry gives, in this order: what the file is for; what it looks like; what it holds; what it needs; spec status and readers; census; open questions.

## Index

| Entry | Kind | Census (01) | Spec status | Reader in code |
| :--- | :--- | ---: | :--- | :--- |
| [`.o3d`](#o3d) | binary mesh | 174,722 | 🟢 | `opts-omsi-binary` |
| [`.x`](#x) | DirectX mesh | 11,113 | 🟢 | `opts-omsi-binary` |
| [`.rdy`](#rdy) | cached terrain mesh | 8,198 | 🟡 (misc-types) | none |
| [`.dds`](#dds) | texture container | 117,462 | 🟡 | `opts-bevy` (texture load) |
| [`.bmp`](#bmp) | texture and image | 55,126 | 🟡 | `opts-bevy` (texture load) |
| [`.tga`](#tga) | texture with alpha | 21,890 | 🟡 | `opts-bevy` (texture load) |
| [`.png`, `.jpg`, `.jpeg`](#png-jpg-jpeg) | texture containers | 16,017 / 31,067 / 15 | 🟡 | `opts-bevy` (`.png`, `.jpg` only) |
| [`.surf`](#surf) | surface image beside a texture | 1,631 | 🟡 | `opts-road-surf` |
| [`<texture>.cfg`](#texture-cfg) | texture property file | not in 01 | 🟢 | `opts-bevy` (3 keywords) |
| [`.rra`](#rra) | BMP beside textures | 74 | 🟡 (misc-types) | none |
| [`.itx`](#itx) | remote texture list | 10 | 🟡 stub | none |
| [`.ipr`](#ipr) | date record for `.itx` | 10 | 🟡 stub | none |
| [`.sco`](#sco) | scenery object | 61,094 | 🟢 | `opts-omsi-scenery` |
| [`.sli`](#sli) | spline profile | 16,878 | 🟢 | `opts-omsi-scenery` |
| [`.sichtbar`, `.unsichtbar`](#sichtbar) | visibility twins of `.sli` | 3 / 3 | 🟡 stub | none |
| [`.xsli`](#xsli) | spline-editor project | 5 | 🟡 stub | none |
| [Backup copies](#backup-copies) | `.bu`, `.bak` and others | 1,378 (`.bu`) and others | mention only | none |
| [`.bus`](#bus) | vehicle definition | 1,497 | 🟢 | `opts-omsi-vehicles` |
| [`.ovh`](#ovh) | non-player vehicle definition | 1,265 | 🟡 (misc-types) | no own module |
| [`.hof`](#hof) | bus operating data | 626 | 🟢 | `opts-omsi-vehicles` |
| [`model.cfg`](#model-cfg) | vehicle rendering manifest | in `.cfg` total | 🟢 | `opts-omsi-vehicles` |
| [`paths.cfg`](#paths-cfg) | passenger path graph | in `.cfg` total | 🟢 | `opts-omsi-vehicles` |
| [`passengercabin.cfg`](#passengercabin-cfg) | passenger cabin layout | in `.cfg` total | 🟢 | `opts-omsi-vehicles` |
| [`sound.cfg`](#sound-cfg) | vehicle sound rules | in `.cfg` total | 🟢 | `opts-omsi-sound` |
| [`.hum`](#hum) | pedestrian and driver profile | 61 | 🟢 | `opts-omsi-text` |
| [`.org`](#org) | fleet number and plate pools | 399 | 🟢 | `opts-omsi-text` |
| [`.zug`](#zug) | train consist | 268 | 🟢 | `opts-omsi-scenery` |
| [`.cti`](#cti) | repaint preset | 3,361 | 🟡 | `opts-omsi-text`, `opts-repaints` |
| [`.off`](#off) | switched-off `.cti` | 7 | 🟡 stub | none |
| [`.rpc`](#rpc) | repaint template set | 143 | 🟡 (repaints) | none |
| [`.ocu`](#ocu) | vehicle-use rules per line | 9 | 🟡 (misc-types) | none |
| [`.amf`](#amf) | add-on manifest | 43 | 🟡 (misc-types) | none |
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
| [`.olf`](#olf) | language string table | 42 | 🟡 (misc-types) | none |
| [`.oop`](#oop) | option preset | 75 | 🟡 (misc-types) | none |
| [`.wav`](#wav) | sound sample | 45,618 | 🟡 | `opts-wav` |
| [`.mp3`](#mp3) | compressed sound | 18 | none | none |
| [`.wavx`](#wavx) | odd-extension WAV | 1 | mention only | none |
| [`.osc`](#osc) | vehicle script | 6,200 | 🟢 | `opts-sim` |
| [`*_varlist.txt`, `*_stringvarlist.txt`](#varlist) | variable name lists | in `.txt` total | 🟢 | `opts-omsi-text` |
| [`*_constfile.txt`](#constfile) | constant files | in `.txt` total | 🟢 | `opts-omsi-text` |
| [`program/*.txt`, `callbacklist_*.txt`](#program-lists) | engine vocabulary lists | 10 in `program/`, 32 in `Scripts/` | 🟡 | not traced |
| [`envir.cfg`](#envir-cfg) | sun and sky settings | 1 | ✅ (partly) | `opts-omsi-text` |
| [`.owt`](#owt) | weather preset | 86 | ✅ | `opts-omsi-weather` |
| [`options.cfg`](#options-cfg) | engine options and last state | 1 | 🟡 | none |
| [`keyboard.cfg`, `gamectrler.cfg`](#input-cfg) | key and controller bindings | in `Inputs/` (5 files) | 🟡 | `opts-omsi-text` (keyboard only) |
| [`.kyb`](#kyb) | key name table | 2 | 🟡 stub | none |
| [`.opl`](#opl) | plug-in variable declaration | 1 | 🟡 | none |
| [`.kennz`](#kennz) | licence-plate records | 2 | 🟡 stub | none |
| [`.dat`](#dat) | star table | 5 | 🟡 stub | none |
| [`.html`](#html) | tutorial and menu pages | 1,318 | 🟡 stub | none |
| [`.cfg` (generic)](#cfg) | hub for `.cfg` sub-types | 22,874 | 🟡 hub | per sub-type |

Files outside this list (executables, archives, PDFs, editor sources, Windows metadata, `.ini`, `.vdf`, `.xml` and others) are listed in [Non-OMSI and unspecified files](#non-omsi-and-unspecified-files). They are not OMSI formats in the spec sense.

---

## Meshes and models

<a id="o3d"></a>

### `.o3d`

- **Spec page.** [`binary/o3d.md`](../../src/formats/binary/o3d.md)

- **Purpose.** OMSI's native triangle-mesh container. One file holds one mesh. [H] (spec: `binary/o3d.md`, Overview)
- **Looks like.** Binary, little-endian. A 3, 4 or 8 byte header that depends on the version; the version bytes 1, 3, 4, 5 and 7 occur. [C] (`binary/o3d.md`, General Structure). Embedded strings are single-byte text; the encoding of texture names is open (Q-009). [H]
- **Holds.** A vertex array, a triangle list with a per-triangle material index, a material list (colour parameters and a texture file name), an optional 4×4 matrix and optional per-vertex bone weights. [H] (`binary/o3d.md`). Axes: +X right, +Y up, +Z forward, left-handed. [M: T01] UV origin top-left. [M: T02]. Header flag bit 0 switches face indices to 32 bit. [C][M: T05] Stamp field (v4+) is ignored by the runtime loader. [M: T05]
- **Needs.** Material texture names resolve by the texture rules in [`.dds`](#dds) and [`.bmp`](#bmp). The folder a `[mesh]` path is relative to is unsettled. [`model.cfg`](#model-cfg) says the vehicle `model\` folder; the install resolves 97.4 % of vehicle meshes from the config's own folder and 4.3 % from `model\` [C: 04 row 1, scan 2026-11-27]. Scenery `[mesh]` names resolve 91.8 % from the `model\` sub-folder [C: 04]. Open: [ISS-099](../../dev/issues/ISS-099-model-cfg-mesh-base-rule.md).
- **Spec status and readers.** Spec header 🟢 "structure corpus-verified; field semantics and coordinate space confirmed by mutation testing". The mutation claims are the cited [M] tags above, subject to ISS-098. Reader: the parser is `crates/opts-omsi-binary/src/formats/o3d/` (its header is documented as `opts-core` in the spec, see ISS-103). Consumer: `crates/opts-bevy/src/loader.rs:10` imports `opts_core::formats::o3d`, the facade re-export [K, checked 2026-11-27].
- **Census.** 174,722 files, 5.9 GiB [C: 01, 2026-11-27]. The spec's own walk covers 165,750 non-empty files [C: `binary/o3d.md`, date per page]. 02 gives 165,766 from the 2026-10-04 inventory; not used here.
- **Open.** Q-007 (name length byte disagrees with name in about 30 files), Q-008 (two files with a different leading signature; analysis stopped by project policy), Q-010 (bone names against `model.cfg`). ISS-098 (mutation citations). ISS-099 (mesh base).
- **Not to be confused with.** `.o3d_` (one file, a variant name, not parsed; 01). The mesh-space "Y-up" row in the coordinate glossary is the same fact seen from the engine side.

<a id="x"></a>

### `.x`

- **Spec page.** [`binary/x.md`](../../src/formats/binary/x.md)

- **Purpose.** Microsoft's DirectX mesh container, used as an alternative to `.o3d` for meshes named in `.sco` and vehicle configs. [H] (`binary/x.md`, Overview)
- **Looks like.** Mostly text: a 16 byte header `xof ` then version (`0303` in 8,129 of 8,145 spec files), format (`txt ` or `bin `), and float size. [C] (`binary/x.md`, Header). CRLF line endings. Binary `.x` files are rare (26 in the spec's count). [C]
- **Holds.** Frames, a frame transform matrix, a mesh with vertices, faces (3 or 4 vertices; quads are triangulated by OMSI [M: T10]), a material list (or a reference to a top-level `Material`) and one texture coordinate per vertex. [H] (`binary/x.md`). OMSI applies `FrameTransformMatrix`, including axis swap and scale. [M: T11]. Material references resolve by name. [M: T12]
- **Needs.** Texture file names from the material list, resolved like the other textures. Keys that name `.x` files: `.sco` `[mesh]`, `[collisionsmesh]` (the spelling that occurs) and `[collision_mesh]`, and vehicle `[mesh]` [C: `binary/x.md`, counts 3,282, 505, 23 and 1,701].
- **Spec status and readers.** Spec header 🟢 "DirectX text structure verified; runtime behaviours confirmed by mutation testing" (ISS-098 applies to the [M] tags). Reader: `crates/opts-omsi-binary/src/formats/x/`. Mesh loading: `crates/opts-bevy/src/loader.rs:9` calls `x_mesh_to_bevy_meshes` [K, 2026-11-27].
- **Census.** 11,113 files [C: 01, 2026-11-27; 01's extension key is lower-cased, so `.X` is included]. The spec gives 8,145 files from the 2026-10-04 inventory. The two counts disagree; 01 is used.
- **Open.** None blocking in the spec's own table (Q-X01 and Q-X02 closed by [M: T10–T12]). The mutation records are the open point (ISS-098).

<a id="rdy"></a>

### `.rdy`

- **Spec page.** [`text/misc-types.md`](../../src/formats/text/misc-types.md)

- **Purpose.** A cached terrain mesh for one map tile, built from the tile's height grid. [C] (`text/misc-types.md`, `.rdy` section)
- **Looks like.** An `.o3d`-format file. Header `84 19 07 01` or `84 19 05 01`, with four more bytes in some files. 32-bit face indices. A 61 by 61 vertex grid and 7,200 triangles in the common case. [C] (misc-types). Some caches hold extra vertices where terrain is shaped to spline alignments; 103 of 292 in one map. [C] (misc-types, Correction 2026-10-26).
- **Holds.** Terrain geometry only. Vertices are (x, height, y) in tile metres. [C] (misc-types)
- **Needs.** The tile's `.map.terrain` file with the same base name. The spec says OPTS can rebuild the mesh from `.terrain` instead. [C] (misc-types)
- **Spec status and readers.** Specified only in `text/misc-types.md`, which is 🟡. No reader: a grep for `"rdy"` in `crates/` finds nothing [K, 2026-11-27]. This is a spec-only type.
- **Census.** 8,198 files [C: 01]. misc-types and 02 give 5,590 (the same files, counted with the 2026-10-04 inventory). ISS-107 covers the difference.
- **Open.** ISS-104 (is the cache needed). Q-MS07 (is it regenerated by OMSI when missing?) ❓.

---

## Textures and images

<a id="dds"></a>

### `.dds`

- **Spec page.** [`textures.md`](../../src/formats/textures.md)

- **Purpose.** DirectX texture container and the main texture format for vehicles, buildings and map ground masks. [C] (`textures.md`, Where and what)
- **Looks like.** A public DDS container, compressed, with optional mipmaps. The spec does not restate DDS. A DX10 header variant (9 files) needs a 20 byte extension that D3D9 does not load. ❓ Q-TX02. [C]
- **Holds.** Texture pixels. Image origin is top-left for DDS block formats; bottom-up for BMP and most TGA. [H] (`textures.md`). Mapping that origin to mesh UV is blocked by Q-TX07.
- **Needs.** Names come from material keys: `.o3d` material, `.x` `TextureFilename`, vehicle `[matl_*]`, scenery `[matl]`, spline `[matl]`. Search order in the spec: the object's or vehicle's `texture\` folder, then the global folder. [C: 04, Chain B, 82.4 %]. Fallback: when a `.bmp` is missing, OMSI loads a `.dds` of the same base name. [M: T204] The spec header says no mutation test was run; ISS-098 applies. Other extensions are not part of the fallback in the spec. The code tries `dds`, `bmp`, `tga`, `png`, `jpg` in each folder, then a name search anywhere under the install [K: `crates/opts-bevy/src/model/texture_load.rs:75-93`, 2026-11-27]. This differs from the spec; see ISS-100.
- **Spec status and readers.** Spec 🟡 Draft (`textures.md`). Lookup: `crates/opts-bevy/src/model/texture_load.rs` [K]. The decoders are named by 02 under `crates/opts-bevy/src/texture/` and were not re-checked here. The spec's metadata names `opts_core::formats::texture`, which does not exist [K; ISS-103].
- **Census.** 117,462 files, 108.4 GiB [C: 01, 2026-11-27]. The spec gives 99,815 (2026-10-04); not used.
- **Open.** Q-TX07 (🔴 High, blocks UV-to-origin rules; ISS-098 for the T02 citation). Q-TX02 and Q-TX04 (container variants and non-power-of-two sizes). Q-R03 and ISS-100 (fallback chain, blocks the `.dds` fallback entry). Q-R09 and ISS-101 (scenery texture names that dangle, 5,274 of 29,961 [C: 04]).

<a id="bmp"></a>

### `.bmp`

- **Spec page.** [`textures.md`](../../src/formats/textures.md)

- **Purpose.** An older image format used for textures, bump maps, lightmaps (`*.LM.bmp`), map overview images, font glyph sheets and ticket textures. [C] (`textures.md`; `map/tiles.md`; 01 Fonts/)
- **Looks like.** Standard BMP. Paletted bitmaps are one of the traps the spec lists. [H] (`textures.md`)
- **Holds.** Pixels, which may be alpha-only. [H] (`textures.md`)
- **Needs.** A `<name>.bmp.cfg` beside it may give surface properties ([`texture.cfg`](#texture-cfg)). The `.dds` fallback above applies when it is missing. [M: T204]
- **Spec status and readers.** Spec 🟡 (`textures.md`). Readers as for [`.dds`](#dds). The code's fallback list starts with `dds` and then `bmp` [K: `texture_load.rs:79`].
- **Census.** 55,126 files, 40.1 GiB [C: 01, 2026-11-27]. The spec gives 45,575 (2026-10-04); not used.
- **Open.** Q-TX07 (🔴 High). Q-TX03 (alpha modes, [M: T205] as cited).
- **Not to be confused with.** The `.bmp` in the install root (`Karte.bmp`, `Netzplan.bmp`), which are not OMSI texture data (01 Q-I06).

<a id="tga"></a>

### `.tga`

- **Spec page.** [`textures.md`](../../src/formats/textures.md)

- **Purpose.** Textures with alpha, used for trees, humans and vehicle parts. [H] (`textures.md`, table)
- **Looks like.** Standard TGA. Bottom-up origin, see Q-TX07. [H] (`textures.md`)
- **Holds.** Pixels with alpha. [H]
- **Needs.** Same name rules as [`.dds`](#dds). Human models name `.tga` textures [H: `text/humans.md`, overview].
- **Spec status and readers.** Spec 🟡 (`textures.md`). Reader: texture fallback list `crates/opts-bevy/src/model/texture_load.rs:79` [K].
- **Census.** 21,890 files, 35.5 GiB [C: 01]. Spec: 19,717 (2026-10-04).
- **Open.** Q-TX07. The `.tga_berlin` variant (1 file, 16 MiB; 01) is not analysed.

<a id="png-jpg-jpeg"></a>

### `.png`, `.jpg`, `.jpeg`

- **Spec page.** [`textures.md`](../../src/formats/textures.md)

- **Purpose.** Newer add-on sources and photographic textures. [C] (`textures.md`)
- **Looks like.** Standard PNG, JPEG. [C] (the spec's list of containers)
- **Holds.** Pixels. [H]
- **Needs.** Same name rules as [`.dds`](#dds). The code's fallback list includes `png` and `jpg`, and does not include `jpeg` [K: `texture_load.rs:79`]. Whether OMSI loads `.jpeg` is ❓ (Q-TX05 in 02).
- **Spec status and readers.** Spec 🟡 (`textures.md`). Readers: `texture_load.rs:79` for `png` and `jpg` only [K].
- **Census.** `.png` 16,017 (9.6 GiB), `.jpg` 31,067 (3.4 GiB), `.jpeg` 15 [C: 01].
- **Open.** Q-TX05 ❓ for `.jpeg`.

<a id="surf"></a>

### `.surf`

- **Spec page.** [`textures.md`](../../src/formats/textures.md)

- **Purpose.** Disputed. The spec calls it a BMP image beside a texture. The code reads it as a height map beside a texture.
  - Spec: `textures.md` lists `.surf` as covered; `map/tiles.md` says "images beside textures" [C: tiles.md, 1,280 files]; `text/misc-types.md` says "BMP images beside textures" [C].
  - Code: `crates/opts-road-surf/src/lib.rs:1-2` says a street texture may have a `.surf` bitmap beside it (for example `koppstein_1.dds.surf`), whose red channel is a height map [K, 2026-11-27]. `crates/opts-world-load/src/road_surf_load.rs:1` decodes it (M-0146) [K].
- **Looks like.** An image file. [C] (spec)
- **Holds.** Per the code: a grey height map, mid-grey is level. [K]
- **Needs.** The texture it sits beside (`<texture>.surf`, same base name). [K: `road_surf_load.rs:12`]
- **Spec status and readers.** Spec 🟡 (`textures.md`, misc-types). Reader: `crates/opts-road-surf` [K].
- **Census.** 1,631 files, 743.6 MiB [C: 01]. Spec and 02 give 1,280 and 1,182 (other dates).
- **Open.** Which description is right, the spec's "BMP image" or the code's height map. ❓ Q-KB13 (new, for the owner). Until that is closed, the spec should not be cited for the meaning.

<a id="texture-cfg"></a>

### `<texture>.cfg` (texture property file)

- **Spec page.** [`text/texture-cfg.md`](../../src/formats/text/texture-cfg.md)

- **Purpose.** A file that sits beside a texture and gives it behaviour: surface type (for tyre sound, grip), whether it gets wet, whether terrain maps it. [C] (`text/texture-cfg.md`, Overview)
- **Looks like.** Keyword text. A `[keyword]` on its own line, parameters on following lines. Keyword sets: `[surface]` alone in 4,623 files; `[moisture]` with `[surface]` in 2,574 files, and so on. [C] (texture-cfg.md, General Structure). Encoding UTF-8 or ASCII. [C]
- **Holds.** `[surface]` surface-type number; `[moisture]`, `[puddles]`, `[terrainmapping]`. [C]
- **Needs.** A name built from the texture file name plus `.cfg`, for example `str_asphdrk.bmp.cfg`. Found in the `Texture` folder and in the `texture` sub-folder of objects and splines. A few carry the `.sli` extension. [H] (texture-cfg.md; `sco-sli-audit.md`)
- **Spec status and readers.** Spec header 🟢 "Specified", module `opts_core::formats::texture_cfg`, which does not exist. The reader is `crates/opts-bevy/src/texture/cfg_flags.rs`; it reads three keywords [K; 02 mismatch 2]. The 🟢 status is stronger than the reader; see ISS-103.
- **Census.** 12,000 files: `*.bmp.cfg` 7,071, `*.dds.cfg` 4,696, others. [C: spec, date per page 2026-10-07]. Not separately counted in 01; 01's `.cfg` total is 22,874 and includes these.
- **Open.** The spec's own "no mutation test" note on the page (line 134) is an unrun test, not a result. ❓ Q-KB13.

<a id="rra"></a>

### `.rra`

- **Spec page.** [`text/misc-types.md`](../../src/formats/text/misc-types.md)

- **Purpose.** A BMP beside textures, purpose not known. [H] (`text/misc-types.md`, Image and authoring files; 02 says purpose unknown)
- **Looks like.** BMP. ❓ (no Q-ID on the spec's claim; Q-KB13)
- **Holds.** ❓ Unknown.
- **Needs.** ❓ Unknown.
- **Spec status and readers.** Spec: in misc-types 🟡. No reader (`"rra"` literal not in `crates/`) [K]. Spec-only type.
- **Census.** 74 files, 8.2 MiB [C: 01]. misc-types and 02 give 36 (2026-10-04).
- **Open.** ISS-104 (spec-only types). Q-KB13.

<a id="itx"></a>

### `.itx`

- **Spec page.** [`itx.md`](../../src/formats/itx.md)

- **Purpose.** A list of remote textures and where they are saved locally. [H] (stub `itx.md`). The purpose as an advertising-texture download is ❓ Q-KB01.
- **Looks like.** Entries separated by a blank line. Each entry is two lines: a URL, then a local relative path in backslash form. [H] (stub)
- **Holds.** URL and local path pairs. [H]
- **Needs.** Companion [`.ipr`](#ipr) of the same base name (10 of 10 pairs). [C: stub]
- **Spec status and readers.** Stub 🟡 (`itx.md`, "observation only"). No reader [K].
- **Census.** 10 files [C: 01] (one in `Texture/PAD-Labs/`).
- **Open.** Q-KB01.

<a id="ipr"></a>

### `.ipr`

- **Spec page.** [`ipr.md`](../../src/formats/ipr.md)

- **Purpose.** A record of dates for the URLs in an `.itx`, probably a last-modified record. ❓ Q-KB02. [H] (stub `ipr.md`)
- **Looks like.** Blank-line-separated records; each line an RFC 1123 date. [H] (stub)
- **Holds.** Dates. [H]
- **Needs.** The `.itx` of the same base name. Counts match for 7 of 9 pairs that have both. [C] (stub)
- **Spec status and readers.** Stub 🟡. No reader [K].
- **Census.** 10 files [C: 01].
- **Open.** Q-KB02.

---

## Scenery and splines

<a id="sco"></a>

### `.sco`

- **Spec page.** [`text/sco.md`](../../src/formats/text/sco.md)

- **Purpose.** One scenery object: a building, tree, lamp, traffic sign or light, junction, bus stop or rail switch. It is the unit that map tiles place. [H] (`text/sco.md`, Overview)
- **Looks like.** Keyword text, CP1252 with a few UTF-8 files. Keywords on their own line; parameters on following lines. Geometry state is sequential: a keyword applies to the most recent `[mesh]`. [H] (sco.md, Overview)
- **Holds.** Meshes and materials; collision; AI, pedestrian and rail traffic paths for junctions; traffic-light timing and which paths each light controls; lights, smoke and particles; scripting hooks (`[script]`, `[varnamelist]`, `[constfile]`, `[sound]`); editor metadata. [H] (sco.md)
- **Needs.**
  - `[mesh]`, `[collision_mesh]` name `.o3d` or `.x` files. The overview says these resolve relative to the object's `model\` folder; the `[mesh]` row gives no rule [spec gap; C: 04 row 7]. Install: 91.8 % resolve from `model\` [C: 04].
  - `[matl]` textures: object `texture\`, then the pack `texture\`, then the global `Texture\` (only 169 names resolve there) [C: 04, 82.4 % resolved].
  - `[script]`: `.osc` files in the object folder, 99.6 % resolved [C: 04].
  - `[sound]`: a sound cfg in the object folder, 95.7 % resolved [C: 04].
  - `[splinehelper]` embeds a `.sli` profile [H: sco.md].
- **Spec status and readers.** Spec 🟢 "Specified". Metadata names `opts_core::formats::sco`; the parser is `crates/opts-omsi-scenery/src/formats/scenery/sco.rs` [K; ISS-103].
- **Census.** 61,094 files [C: 01; the spec gives the same count]. 04 counts 72,879 `[mesh]` references in the scenery pass [C: 04, 2026-11-27].
- **Open.** Q-SCO-001 (`[matl_alpha]` modes; wiki gives 0 to 2; behaviour untested) ❓. Q-SCO-003 (`[LOD]` direction, provisional) ❓. Q-SCO-005, 006, 008 (partly answered; `[crashmode_pole]` open) ❓. Q-KB14 (the `[mesh]` base rule is in the overview but not in the table). ISS-101 (scenery texture references dangle).
- **Not to be confused with.** The map-tile `[object]` block, which places a `.sco` in a tile. A `.sco` is the object definition, not the placement.

<a id="sli"></a>

### `.sli`

- **Spec page.** [`text/sli.md`](../../src/formats/text/sli.md)

- **Purpose.** A cross-section profile that OMSI extrudes along a spline. Roads, sidewalks, rails, embankments, fences and bridges are all `.sli` profiles. [H] (`text/sli.md`, Overview)
- **Looks like.** Keyword text, CP1252 with a few UTF-8. The spec's sample of 12,382 files counts `[profilepnt]` 128,968 times, `[profile]` 55,073, `[texture]` 22,441, `[heightprofile]` 21,984, `[path]` 14,058 [C: sli.md, sample date per page]. Typos `[heightproflile]` and `[heigthprofile]` occur. [C]
- **Holds.** Height profile (`[heightprofile]`), graphical profile (`[profile]`, `[profilepnt]`), textures (`[texture]`, `[matl]`, `[matl_alpha]`), typed paths (`[path]`), rail extras (`[rail_enh]`, `[third_rail]`), terrain-hole profile. [H] (sli.md)
- **Needs.** Textures named by `[texture]` and `[matl]`. The spec says they resolve in the spline's own pack folder (`Splines/<Pack>/texture/`), not the global folder [H: sli.md, Gladbeck example]. Tile `[spline]` entries name `.sli` profiles from the tile root: 96.5 % resolve [C: 04].
- **Spec status and readers.** Spec 🟢 "Specified". Metadata names `opts_core::formats::sli`; the parser is `crates/opts-omsi-scenery/src/formats/scenery/sli.rs` [K; ISS-103].
- **Census.** 16,878 files, 18.9 MiB [C: 01]. 15,825 of them are under `Splines/` [C: 01].
- **Open.** Q-SLI-001 (`[patchwork_chain]` letters), Q-SLI-002 (`[rail_enh]` first value), Q-SLI-003, Q-SLI-005 (`[matl_alpha]` modes, provisional), Q-SLI-006 ❓.
- **Not to be confused with.** Three OMSI-side and editor-side meanings. The **spline** is what the editor lays down. The **profile** (`[profile]`) is the cross-section that the `.sli` supplies. The **path** (`[path]`) is a typed sub-spline that gives lanes for traffic. Strategy §5.4 lists these as homonyms; they are defined on the other domain pages, not here.

<a id="sichtbar"></a>

### `.sichtbar`, `.unsichtbar`

- **Spec page.** [`sichtbar.md`](../../src/formats/sichtbar.md)

- **Purpose.** A visibility twin of a `.sli`. The two variants of a pair differ only in the value of `[matl_alpha]` (0 in the visible one). [H] (stub `sichtbar.md`)
- **Looks like.** A full `.sli` with a credit line in `°°…°°` marks. [H] (stub)
- **Holds.** Standard `.sli` keywords. [H]
- **Needs.** The plain `<name>.sli` beside it. [H]
- **Spec status and readers.** Stub 🟡 ("observation only"). No reader [K: no literal in `crates/`].
- **Census.** 3 `.sichtbar` and 3 `.unsichtbar` [C: 01].
- **Open.** Q-KB03 (what the engine does with the alpha variant) ❓.

<a id="xsli"></a>

### `.xsli`

- **Spec page.** [`xsli.md`](../../src/formats/xsli.md)

- **Purpose.** An XML project file of a spline editor; mirrors a `.sli` with editor bookkeeping. [H] (stub `xsli.md`)
- **Looks like.** XML, root element `SplineProject`. [H] (stub)
- **Holds.** Height profiles, textures, texture wraps, paths, and editor history. [H]
- **Needs.** The `.sli` it describes, beside it. [H]
- **Spec status and readers.** Stub 🟡. No reader [K]. Whether OMSI reads it is ❓ Q-KB04.
- **Census.** 5 files [C: 01].
- **Open.** Q-KB04.

<a id="backup-copies"></a>

### Backup copies

- **Spec page.** [`text/misc-types.md`](../../src/formats/text/misc-types.md)

- **Purpose.** Editor backups of scenery, tiles, timetables, hofs, varlists and scripts. They are not read by the engine [C: `text/misc-types.md`, Backup copies; 02 A].
- **Looks like.** Copies of an original file under a backup extension. [H] (misc-types, Backup copies)
- **Holds.** The copied content. [H] (misc-types, Backup copies)
- **Needs.** Nothing the engine resolves. [02 §Uncovered types A]
- **Spec status and readers.** Mention only (misc-types). No reader [K].
- **Census.** `.bu` 1,378 (9.1 MiB), `.bak` 226, `.aod` 24, `.maptest` 26, `.backup` 9, `.bkp` 8, `.old` 5, `.neu` 1, `.back` 2 [C: 01]. `.bu` is a copy of `.sco`. The spec and 02 give `.bu` as 1,031 (2026-10-04).
- **Open.** None for the engine. ISS-107 (count).

---

## Vehicles

<a id="bus"></a>

### `.bus`

- **Spec page.** [`text/vehicles/bus.md`](../../src/formats/text/vehicles/bus.md)

- **Purpose.** Defines one vehicle: identity, asset references, script list, cameras, physics, attachments and coupling. A `.bus` has no geometry, textures or logic. [H] (`text/vehicles/bus.md`, Overview)
- **Looks like.** Keyword text, CP1252 (Q-005 in the page). `[keyword]` on its own line; the closing `]` must be the last character. A count line precedes counted lists. [H] (bus.md)
- **Holds.** `[model]`, `[sound]`, `[sound_ai]`, `[paths]`, `[passengercabin]`, `[script]`, `[varnamelist]`, `[constfile]`, `[number]`, `[registration_list]`, `[mass]`, `[boundingbox]`, `[couple_back]` and others. [H] (bus.md)
- **Needs.** All keys resolve relative to the `.bus`'s folder [C: 04 table]. Resolution rates: `[model]` 99.7 %, `[sound]` 97.7 %, `[script]` 99.99 %, `[varnamelist]` 99.99 %, `[constfile]` 99.9 % [C: 04]. `.bus` does not reference `.hof` files [H: hof.md].
- **Spec status and readers.** Spec 🟢 "Ready for Implementation". Metadata names `opts_core::formats::bus`; the parser is `crates/opts-omsi-vehicles/src/formats/vehicles/bus/` [K; ISS-103].
- **Census.** 1,497 files, 11.7 MiB [C: 01 census]. 01's content table counts 1,492 files named `.bus`. The 01 figures disagree with each other (ISS-107). 02 gives 1,485 (2026-10-04).
- **Open.** Q-003 (`[couple_back]` second parameter, reopened 2026-10-14) ❓. Q-006 answered: OMSI crashes on a count mismatch; the spec says OPTS logs and proceeds. The code takes the declared count; its warning is unverified [C: 04 row 4]. Q-002 and Q-004 ❓ (page table).

<a id="ovh"></a>

### `.ovh`

- **Spec page.** [`text/misc-types.md`](../../src/formats/text/misc-types.md)

- **Purpose.** A vehicle definition for AI, rail, air and other non-player vehicles, with the same grammar as `.bus`. [H] (`text/misc-types.md`, `.ovh`)
- **Looks like.** Keyword text, same grammar as [`.bus`](#bus). [H]
- **Holds.** As `.bus`. [H]
- **Needs.** Named by root-relative lines in [`ailists.cfg`](#ailists-cfg): 1,600 of 1,679 lines resolve across `.bus`, `.ovh` and `.zug` [C: 04]. The code's documentation counts `.bus` and `.ovh` together ("2,752 `.bus`/`.ovh` files") [K: `crates/opts-omsi-vehicles/src/formats/vehicles/bus/extras.rs:27`].
- **Spec status and readers.** Spec: misc-types 🟡. Its metadata names `opts_core::formats::ovh`, which does not exist. There is no dedicated module. 02 says the `.bus` path or list and train code reads it; the spec says it should be loaded by the `.bus` parser, not verified in code [02 mismatch 4].
- **Census.** 1,265 files [C: 01]. misc-types gives 1,061 (inventory 2026-10-04).
- **Open.** Whether `.ovh` gets its own parser or shares `.bus` (02 open). ❓ Q-KB13.

<a id="hof"></a>

### `.hof`

- **Spec page.** [`text/vehicles/hof.md`](../../src/formats/text/vehicles/hof.md)

- **Purpose.** Operating data for one bus: destinations, stop names, route and trip definitions. One bus model serves many cities by swapping its hof. [H] (`text/vehicles/hof.md`, Overview)
- **Looks like.** Keyword-based text with tab-separated tables, CP1252. [H] (hof.md, metadata row)
- **Holds.** Destination and stop strings for destination displays, roller blinds and IBIS; `[global_strings]` slots; terminus and stop rows. [H] (hof.md). The strings land in string variables (`Matrix_Terminus`, `IBIS_busstop_name`). [H]
- **Needs.** The `.bus` does not reference the hof. The hof declares which vehicles it applies to. [H: hof.md]. A depot line in `ailists.cfg` names a `.hof` (second line of `[aigroup_depot]`, lists.md Q-L01). Whether the game reads the `.hof` folders moved by the install's local scripts is open (01 Q-I05).
- **Spec status and readers.** Spec 🟢. Metadata names `opts_core::formats::hof`; the parser is `crates/opts-omsi-vehicles/src/formats/vehicles/hof.rs` [K; ISS-103].
- **Census.** 626 files, 49.5 MiB [C: 01]. 02 gives 27,729 from the 2026-10-04 inventory. The two may differ in scope; no report explains the gap. Q-KB15.
- **Not to be confused with.** **Depot** is the facility, or the AI depot group in `ailists.cfg`. **Hof** is the file, a German word for yard or depot (strategy §5.4; hof.md line 17).
- **Open.** Q-KB15 (count). Q-I05 (01). The spec's own rows are closed by the page's ✅ marks (Q-HOF-001 to 003).

<a id="model-cfg"></a>

### `model.cfg`

- **Spec page.** [`text/vehicles/model_cfg.md`](../../src/formats/text/vehicles/model_cfg.md)

- **Purpose.** The rendering manifest of a vehicle: geometry, materials, animations, lights and interactivity. [H] (`text/vehicles/model_cfg.md`, Overview). The page covers the `[model]` variant of `.cfg`. Paths and cabin variants are separate pages.
- **Looks like.** Keyword text, CP1252. A `[mesh]` keyword opens a mesh block; later keywords belong to it until the next `[mesh]` or a state switch. A blank parameter line is an empty value for fixed-count keywords (P-1013). [H] (model_cfg.md)
- **Holds.** Mesh list with `[LOD]` thresholds (camera distance in metres, exclusive bands) and `[newanim]` animation blocks composed hierarchically (M-0017). Material keys `[matl_envmap]`, `[matl_lightmap]`, `[matl_nightmap]`, `[matl_freetex]`, `[matl_bumpmap]`. Lights `[light_enh]`, `[light_enh_2]` (23 lines without a bitmap, 24 with), `[interiorlight]` (8 lines). [C: sco-sli-audit.md and model_cfg Q-006, Q-007]
- **Needs.**
  - `[mesh]` names an `.o3d` or `.x`. The spec says the path is relative to the vehicle's `model\` folder. Install: 97.4 % resolve from the config's own folder, 4.3 % from `model\` [C: 04 row 1]. The code (`crates/opts-mesh-dir/src/lib.rs:1-8`) defaults to the config's folder and takes `model\` when that resolves more meshes [K]. The spec is behind the code. ISS-099.
  - `[matl_*]` textures resolve in the vehicle's `Texture\` folder: 89 to 97 % except `[matl_bumpmap]` at 36.6 % [C: 04].
  - `[matl_freetex]` names a texture folder and a string variable [H: model_cfg.md].
- **Spec status and readers.** Spec 🟢 "Ready for Implementation". Metadata names `opts_core::formats::model_cfg`; the parser is `crates/opts-omsi-vehicles/src/formats/vehicles/model/` [K; ISS-103].
- **Census.** Not counted separately in 01 (all `.cfg` 22,874). 04 counts 1,493 `.bus` `[model]` references, 1,488 resolve (99.7 %) [C: 04].
- **Open.** Q-R01 (🔴 High; ISS-099). Q-R02 and ISS-101 (63 % of `[matl_bumpmap]` names are absent [C: 04]). model_cfg Q-004 (`[matl_item]`), Q-005 (`[light_enh]` line count), Q-008 (`[smoke]` parameters) ❓.
- **Not to be confused with.** The `Model` folder (a vehicle's folder) and the `model\` sub-folder (the path prefix in `[mesh]`). They are different things; the rule above depends on which is meant.

<a id="paths-cfg"></a>

### `paths.cfg`

- **Spec page.** [`text/vehicles/paths_cfg.md`](../../src/formats/text/vehicles/paths_cfg.md)

- **Purpose.** The passenger path graph for one vehicle segment: pathpoints (nodes) and pathlinks (edges). [H] (`text/vehicles/paths_cfg.md`, Overview)
- **Looks like.** Keyword text. Implicit indexing is used throughout: a pathpoint is referred to by its position. [H] (paths_cfg.md)
- **Holds.** Pathpoints, pathlinks (two-way by default; `[pathlink_oneway]` for one-way links) [C: M-0006, as cited by the page], coordinates in segment-local space. [C: M-0020, as cited]
- **Needs.** Referenced by `.bus` `[paths]` (bus folder rule). 1,351 of 1,357 references resolve (99.6 %) [C: 04]. `passengercabin.cfg` refers to these pathpoints by index.
- **Spec status and readers.** Spec 🟢. Metadata names `opts_core::formats::paths_cfg`; parser `crates/opts-omsi-vehicles/src/formats/vehicles/paths.rs` [K; ISS-103].
- **Census.** In `.cfg` total only.
- **Open.** Q-001 and Q-002 are closed in the page. Other rows of the page's table are not restated here. ❓ Q-KB13.

<a id="passengercabin-cfg"></a>

### `passengercabin.cfg`

- **Spec page.** [`text/vehicles/passengercabin_cfg.md`](../../src/formats/text/vehicles/passengercabin_cfg.md)

- **Purpose.** The interior layout of a vehicle as the passenger simulation sees it: seats and standing positions, driver position, entry and exit pathpoints, ticket equipment, links between segments. [H] (`text/vehicles/passengercabin_cfg.md`, Overview)
- **Looks like.** Keyword text. It has no geometry, textures or animation. [H]
- **Holds.** `[passpos]` positions, `[entry]`, `[exit]`, `[stamper]`, `[ticket_sale]`, `[illumination_interior]`; the flag `{noticketsale}`. [H] (page Open Questions, closed rows)
- **Needs.** Pathpoint indices from [`paths.cfg`](#paths-cfg); light indices from [`model.cfg`](#model-cfg) (`[illumination_interior]` takes up to four). [H]
- **Spec status and readers.** Spec 🟢. Metadata names `opts_core::formats::passengercabin_cfg`; parser `crates/opts-omsi-vehicles/src/formats/vehicles/cabin.rs` [K; ISS-103].
- **Census.** In `.cfg` total only. 04: 1,357 `.bus` `[passengercabin]` references, 99.6 % resolve [C: 04].
- **Open.** Q-001 to Q-003 are closed in the page.

<a id="sound-cfg"></a>

### `sound.cfg`

- **Spec page.** [`text/vehicles/sound_cfg.md`](../../src/formats/text/vehicles/sound_cfg.md)

- **Purpose.** Every sound a vehicle emits, with the rules for when it plays, where it is heard from, and how its volume and pitch respond to simulation state. [H] (`text/vehicles/sound_cfg.md`, Overview)
- **Looks like.** Keyword text. Modifier keywords attach to the most recent `[sound]` or `[loopsound]`. [H] (sound_cfg.md, Order matters)
- **Holds.** `[sound]` (player), `[sound_ai]` (AI), `[loopsound]`, `[volcurve]`, `[conditionSingle]`, `[trigger]`. [H]
- **Needs.** `.wav` names relative to the cfg folder, its `Sound\` sub-folder, or the vehicle's `Sound\`; `..\` reaches shared sounds [H: sound_cfg.md; wav.md]. Float variables bind by name to [`varnamelist`](#varlist). `[trigger]` listens for the event names scripts raise [H]. Resolution: `[sound]` 97.7 % and `[sound_ai]` 99.1 % of references from a `.bus` [C: 04]. The `.wav` names inside resolve at 98.8 %; three need the vehicle's `Sound\` folder [C: 04].
- **Spec status and readers.** Spec 🟢. Metadata names `opts_core::formats::sound_cfg`; the code has no `sound_cfg` identifier. The reader is the crate `crates/opts-omsi-sound/` [K; 02 mismatch 3].
- **Census.** In `.cfg` total only.
- **Open.** Q-SND-001 (`[loopsound]` lines 2 and 5), Q-SND-002 (optional fifth `[3d]` value) ❓. Q-R04 (whether `Sound\` acts as a base in OMSI) ❓.

<a id="hum"></a>

### `.hum`

- **Spec page.** [`text/humans.md`](../../src/formats/text/humans.md)

- **Purpose.** A pedestrian or driver definition: an anthropometric and kinematic profile. It names a model manifest and does not hold geometry. [H] (`text/humans.md`; code doc `crates/opts-omsi-text/src/formats/humans/mod.rs:3`)
- **Looks like.** Keyword text, CP1252. [H]
- **Holds.** `[model]` (a `model\<name>.cfg`), stature and skeleton proportions, walk parameters. [H]
- **Needs.** `[model]` names a `model.cfg` in the `.hum`'s parent folder. [H: humans.md]. 04: `humans.txt` and `drivers.txt` in map folders name `.hum` files at 100 % [C: 04].
- **Spec status and readers.** Spec 🟢 "Specified & implemented". Reader: `crates/opts-omsi-text/src/formats/humans/` [K].
- **Census.** 61 files [C: 01]. The spec says 58 corpus files parse [C: humans.md, date per page]. The gap is not explained.
- **Open.** Q-HUM01 (walk-cycle equations, 🟡) and Q-HUM02 (skin weights above four bones) ❓.

<a id="org"></a>

### `.org`

- **Spec page.** [`text/org.md`](../../src/formats/text/org.md)

- **Purpose.** A pool of identifiers that a vehicle draws from when it is created: fleet numbers or number plates. [H] (`text/org.md`, Overview)
- **Looks like.** One identifier per line, no keywords, no comments, CRLF line endings. [H] (org.md, General Structure). Encoding ASCII or UTF-8 (380 of 385), CP1252 (5). [C]
- **Holds.** Identifiers. Each spawned vehicle takes one. [H]
- **Needs.** Named by `.bus` or `.ovh` keys relative to the vehicle's folder: `[number]` (1,103 of 1,109 resolve) and `[registration_list]` (125 of 129) [C: 04].
- **Spec status and readers.** Spec 🟢. Reader: `crates/opts-omsi-text/src/formats/org/` [K].
- **Census.** 399 files, 1.5 MiB [C: 01]. The spec gives 385 files.
- **Open.** None listed in the page's table.

<a id="zug"></a>

### `.zug`

- **Spec page.** [`text/zug.md`](../../src/formats/text/zug.md)

- **Purpose.** A train consist: the cars of one train, front to back. A `.zug` can also be named as a vehicle in `ailists.cfg`; 53 AI lists do this [C: zug.md]. [H]
- **Looks like.** Pairs of a vehicle file name and a `0` or `1` for orientation. [H: misc-types, `.zug`]. Encoding UTF-8 or ASCII (221 of 223 files in `Trains/`), Windows-1252 (2). [C: zug.md]
- **Holds.** Vehicle file and orientation per car. [H]
- **Needs.** Vehicle files named in it, in `Trains/` (flat folder) or in `Vehicles/` or `Splines/`. [C: zug.md, 2026-10-15 scan: 223, 14, 8]
- **Spec status and readers.** Spec 🟢 "Specified and corpus-checked". Reader: `crates/opts-omsi-scenery/src/formats/trains/zug.rs:58` (`TrainFormation::from_zug`) [K].
- **Census.** 268 files [C: 01]. The spec's scan gives 245 in three folders (2026-10-15). 02 gives 208 (2026-10-04).
- **Open.** None listed in the page's table.

<a id="cti"></a>

### `.cti`

- **Spec page.** [`text/repaints.md`](../../src/formats/text/repaints.md)

- **Purpose.** A repaint preset file: named repaints for one mesh set. [H] (`text/repaints.md`; `text/misc-types.md`, `.cti`)
- **Looks like.** `[item]` blocks, each with three lines: the repaint name, the `[CTCTexture]` slot it fills, and the texture file name. [H] (`crates/opts-omsi-text/src/formats/cti.rs:3`; misc-types). Encoding CP1252 or UTF-8 per file.
- **Holds.** Repaint items. [H]
- **Needs.** The folder named by the `[CTC]` hook in the vehicle `model.cfg`, a scenery `.sco` or a human `model.cfg`. The `.cti` files in that folder are merged. Texture file names resolve in that folder's texture set. [H: repaints.md]
- **Spec status and readers.** Spec 🟡 for the chain (repaints.md); `.cti` grammar 🟡 in misc-types. Readers: `crates/opts-omsi-text/src/formats/cti.rs` and `crates/opts-repaints/src/model.rs:1` [K].
- **Census.** 3,361 files [C: 01]. misc-types gives 3,152 (2026-10-04).
- **Open.** Q-RP01 (what `[CTC]` binds to, 🟡), Q-RP02 (default index 0), Q-RP03 (item-name comparison) ❓. "Selection behaviour unverified" (repaints.md status).

<a id="off"></a>

### `.off`

- **Spec page.** [`off.md`](../../src/formats/off.md)

- **Purpose.** A `.cti` file switched off by renaming it to `.off`. The in-file rule says OMSI searches the folder for `*.cti` and merges every `[item]`; a `.off` file would be skipped. [H] for the quoted rule (stub `off.md`); the skip is inferred ❓ Q-KB05.
- **Looks like.** Exactly the `.cti` grammar, with an optional banner. [H] (stub)
- **Holds.** Repaint items, as `.cti`. [H] (stub)
- **Needs.** As `.cti`. [H] (stub)
- **Spec status and readers.** Stub 🟡. No reader [K].
- **Census.** 7 files [C: 01]. The stub gives 5 (2026-10-04).
- **Open.** Q-KB05.

<a id="rpc"></a>

### `.rpc`

- **Spec page.** [`text/repaints.md`](../../src/formats/text/repaints.md)

- **Purpose.** A repaint-tool template set. [H] (`text/repaints.md`, `.rpc` templates)
- **Looks like.** Not specified in the spec beyond the list. ❓ Q-KB06.
- **Holds.** ❓ Q-KB06.
- **Needs.** ❓ Q-KB06.
- **Spec status and readers.** Named in `repaints.md` (🟡). No reader (`"rpc"` literal not in `crates/`) [K].
- **Census.** 143 files, 59.5 KiB [C: 01]. misc-types gives 142; 02 gives 77.
- **Open.** Q-KB06.

<a id="ocu"></a>

### `.ocu`

- **Spec page.** [`text/misc-types.md`](../../src/formats/text/misc-types.md)

- **Purpose.** "Car use" rules per map line: which vehicles and tours may run. [H] (`text/misc-types.md`, `.ocu`)
- **Looks like.** Keyword lists ending with `[end]`. Keywords `[valid]`, `[line]`, `[number_tour]`, `[type_tour]`, `[types_prefered]`, `[onlytypes]`. [H] (misc-types)
- **Holds.** Dates, line name, tour and fleet-number rows, preference factor, type lists. [H]
- **Needs.** Lives in `maps/<Map>/car_use/`. [C: 01, 9 files]. Named vehicle files. [H]
- **Spec status and readers.** Spec 🟡 (misc-types). No reader [K]. ISS-104.
- **Census.** 9 files [C: 01].
- **Open.** `[type_tour]` semantics ❓ (misc-types). ISS-104.

<a id="amf"></a>

### `.amf`

- **Spec page.** [`text/misc-types.md`](../../src/formats/text/misc-types.md)

- **Purpose.** An add-on manifest, used by OMSI's add-on installer, not needed at run time. [H] (misc-types, `.amf`)
- **Looks like.** `KEY=value` header lines (`ID`, `MAJOR`, `MINOR`, `REVISION`, `BETA`), then `[requires]`…`[requires_end]` and `[uninstall]`…`[uninstall_end]` blocks of backslash paths. [H]
- **Holds.** Add-on identity, required add-on IDs, installed file list. [H]
- **Needs.** The install's file list it names. [H]
- **Spec status and readers.** Spec 🟡 (misc-types). Spec's metadata names `opts_core::formats::amf`, which does not exist. No reader [K]. ISS-104.
- **Census.** 43 files [C: 01]. misc-types and 02 give 22 (2026-10-04).
- **Open.** ISS-104.

---

## Maps and traffic files

<a id="map"></a>

### `.map`

- **Spec page.** [`map/tiles.md`](../../src/formats/map/tiles.md)

- **Purpose.** One map tile: a 300 m square of a map, with placed objects, splines and traffic rules. ❓ The 300 m size is stated in the spec but its test is not cited (Q-M01). [H] (`map/tiles.md`, Overview)
- **Looks like.** Text, keyword blocks such as `[object]`, `[spline]`, `[spline_h]`, `[attachObj]`, `[version]`, `[water]` and `[rule]`. Encoding is UTF-16LE with BOM in 13,151 of 13,938 files; the rest UTF-8 or CP1252. [C: tiles.md, spec sample of 13,938]
- **Holds.** Object placements (`[object]` field 1 names a `.sco`), splines (`[spline]` names a `.sli`), attachments, traffic rules and chrono overlay blocks (`[rule]`, `[relabel]`, `[delete]`, whose semantics are resolved in the page). [H]
- **Needs.** `[object]` and `[spline]` paths are root-relative: 512,272 of 512,383 `[object]` references resolve (99.98 %) and 115,188 of 119,370 `[spline]` references (96.5 %) [C: 04, sample of 40 tiles per map]. Companion files: `.terrain`, `.water`, `.prt`, `.LM.bmp`, `.o3d.hole`, `.surf` [H: tiles.md]. The tile must be listed in [`global.cfg`](#global-cfg).
- **Spec status and readers.** Spec 🟡 Draft (`map/tiles.md`). Parser: `crates/opts-omsi-map/src/formats/map/tile.rs` and `tile/parse.rs` [K].
- **Census.** 18,309 files [C: 01]. 01's content table counts 18,307 `.map` files under `maps/`. The spec gives 13,938 (2026-10-04 or the page's sample).
- **Open.** Q-M01 (🟢 Low in the page: tile size, cell size, origin; test not cited, so ❓ until the ID is found, ISS-098). Q-M02, Q-M03 closed in the page. Q-M05 (versions 11 to 13; `[version]` with two lines in 655 files) 🟡. **Q-M08 is used twice in `tiles.md`** (water texture purpose and `.prt` purpose); the spec owner should renumber. Q-G04 (tile existence, ISS-105).
- **Not to be confused with.** **Map** is the whole level, a folder `maps/<Map>/` with 47 instances [C: 01]. `.map` is one tile file inside it. The square is the "Tile" term in the maps glossary.

<a id="terrain"></a>

### `.terrain`

- **Spec page.** [`map/tiles.md`](../../src/formats/map/tiles.md)

- **Purpose.** The height grid of one tile. [H] (`map/tiles.md`, Overview)
- **Looks like.** Binary, little-endian; `.map.terrain` is always 14,888 bytes. [C: tiles.md]. 60 cells per side. [C: tiles.md]
- **Holds.** Heights. The cell size of 5 m is an inference (Q-M01) ❓.
- **Needs.** The `.map` with the same base name. The `.rdy` cache is derived from it ([`.rdy`](#rdy)).
- **Spec status and readers.** Spec 🟡 (`tiles.md`). Parser: `crates/opts-omsi-map/src/formats/map/terrain.rs` [K].
- **Census.** 14,974 files, 212.6 MiB [C: 01]. The spec counts 12,273 `.map.terrain` files (its own date, 2026-10-04 inventory per 02: 12,277). 01 includes all `.terrain` files; the difference is not explained by the reports.
- **Open.** Q-M01 (cell size, origin) ❓.

<a id="water"></a>

### `.water`

- **Spec page.** [`map/tiles.md`](../../src/formats/map/tiles.md)

- **Purpose.** The water level at the four corners of a tile. [H] (`map/tiles.md`)
- **Looks like.** Binary, always 20 bytes. [C: tiles.md]
- **Holds.** Four water levels. [C]
- **Needs.** The `.map` with the same base name. `[water]` marker in `.map` (1,806 of 1,906 files) [C: tiles.md].
- **Spec status and readers.** Spec 🟡. Parser: `crates/opts-omsi-map/src/formats/map/water.rs` [K].
- **Census.** 1,971 files, 38.5 KiB [C: 01]. The spec counts 1,906 over 40 maps.
- **Open.** Q-M07 (drawing and interpolation; in-engine check needed) ❓. Q-M08 (the per-map `water.tga`, `water_bump.bmp` and `water_envmap.bmp`, never referenced) ❓.

<a id="prt"></a>

### `.prt`

- **Spec page.** [`map/tiles.md`](../../src/formats/map/tiles.md)

- **Purpose.** The used-object list of a tile, with file stamps. [C: `map/tiles.md`, table: 13,341 files, 3,793 empty]
- **Looks like.** Text. [C: tiles.md]
- **Holds.** Object names and stamps. [C]
- **Needs.** Unverified. The spec names no reader.
- **Spec status and readers.** Spec 🟡 (`tiles.md`). **No reader**: a grep for `"prt"` in `crates/` finds nothing [K, 2026-11-27]. The strategy lists `.prt` as "loader not traced" (strategy §9.2). A literal search cannot show that the loader is absent; ISS-102 asks for the trace.
- **Census.** 16,071 files, 54.3 MiB [C: 01]. The spec gives 13,341 `.map.prt` (its own scan), 02 gives 13,344 (2026-10-04).
- **Open.** Q-M08 in `tiles.md` (purpose: cache or ignorable) 🟢 Low. ISS-102.
- **Not to be confused with.** `timeline.prt.cfg`, the chrono path cache in each map folder [spec: chrono.md], a different file.

<a id="hole"></a>

### `.hole`

- **Spec page.** [`map/tiles.md`](../../src/formats/map/tiles.md)

- **Purpose.** Terrain-hole outlines for a mesh. [C: `map/tiles.md`, "`*.o3d.hole` (147)"]
- **Looks like.** Not described in the spec beyond its name. ❓ (no Q-ID on this detail; Q-KB13).
- **Holds.** ❓ Q-KB13.
- **Needs.** The `.o3d` with the same name: the spec's extension is `.o3d.hole`, not `.hole` [C: tiles.md].
- **Spec status and readers.** Spec 🟡 (`tiles.md`). No reader (`"hole"` literal not in `crates/`) [K]. ISS-102.
- **Census.** 260 files, 228.5 KiB [C: 01]. The key in 01 is `.hole`. The spec counts 147 `*.o3d.hole` (2026-10-04 per 02, which gives 147 as well). The two extension keys may cover different sets.
- **Open.** ISS-102. Q-KB13.

<a id="global-cfg"></a>

### `global.cfg`

- **Spec page.** [`map/global-cfg.md`](../../src/formats/map/global-cfg.md)

- **Purpose.** The map manifest: name, description, tile list, ground textures, seasons, traffic density curves and spawn points. [H] (`map/global-cfg.md`, Overview)
- **Looks like.** Keyword text, one keyword per line. Encoding: UTF-16LE with BOM in 42 of 46 files; the rest UTF-8, UTF-8 with BOM, or CP1252. [C: global-cfg.md, Encoding section; the spec's own scan]
- **Holds.** `[map] x y file` tile lines; `[moneysystem]`, `[ticketpack]`, `[groundtex]` (name and three numbers); `[mapcam]`, `[entrypoints]`, `[addseason]`, `[worldcoordinates]`. [H] (global-cfg.md)
- **Needs.** `[map]` file names in the map folder, 14,459 of 16,523 resolve (87.5 %) [C: 04, scan 2026-11-27]. The spec's count is 11,471 of 16,639 (Q-G04) [C: spec]. `[moneysystem]` and `[ticketpack]` resolve from the install root 46 of 47 [C: 04]. `[groundtex]` resolves 98.4 % [C: 04].
- **Spec status and readers.** Spec 🟡 Draft (`map/global-cfg.md`). Parser: `crates/opts-omsi-map/src/formats/map/global.rs` [K].
- **Census.** 47 map folders each hold a `global.cfg` [C: 01]. The spec counts 46 files, including a template (`template/NewMap`).
- **Open.** Q-G01 (🔴 High; meaning of the three `[groundtex]` numbers) ❓. Q-G04 and ISS-105 (tile count). Q-G06 (UTF-8 accepted). Q-G03, Q-G05 ❓.

<a id="osn"></a>

### `.osn`

- **Spec page.** [`map/global-cfg.md`](../../src/formats/map/global-cfg.md)

- **Purpose.** A saved situation: the time, camera, and the vehicles with their variable values. `laststn.osn` is written when OMSI closes, and holds the last state. [H] (global-cfg.md; 01, Install-level files)
- **Looks like.** Text in UTF-16LE with BOM for `laststn.osn` [C: global-cfg.md; 01]. Bracketed sections. [H]
- **Holds.** Name, description, date and time, map, centre tile, camera, vehicle variables. [H] (01, `laststn.osn`)
- **Needs.** A map (`maps\…`) and the vehicles it names. Preview images `*.osn_<a>_<b>.dds` [H: environment.md]. The weather file beside it `*.osn.owt` ([`.owt`](#owt)).
- **Spec status and readers.** Spec 🟡 (`global-cfg.md`, `environment.md`). Parser: `crates/opts-omsi-map/src/formats/map/osn.rs` [K].
- **Census.** 79 `.osn` files, 5.5 MiB [C: 01]: 29 in `Situations/` and 40 `laststn.osn` in maps, plus the install's own `laststn.osn` [C: 01].
- **Open.** Q-G07 (`[egopos]`, vehicle `[vars]` ordering) ❓. Q-G08 (start time on a new game) ❓. Q-I02 (`laststn.osn.owt` against `Weather/*.owt`) ❓.

<a id="ailists-cfg"></a>

### `ailists.cfg`

- **Spec page.** [`map/lists.md`](../../src/formats/map/lists.md)

- **Purpose.** The AI vehicle groups of one map, and the depot vehicle groups. Each `[aigroup_2]` entry names a vehicle file and may give a weight. [H] (`map/lists.md`; `map/timetables.md`; 04 Chain A)
- **Looks like.** Keyword lines with tab-separated entries. The legacy syntax is `[ailist]` and `[aigroup]`. Encodings are detected per file. [H] (lists.md)
- **Holds.** Groups, vehicle lines, weights, depot groups (`[aigroup_depot]`). [H]
- **Needs.** Vehicle lines are root-relative and name `.bus`, `.ovh` or `.zug` files: 1,600 of 1,679 resolve (95.3 %) [C: 04]. 79 lines name a vehicle folder that exists while the file does not [C: 04; Q-R06]. Chrono variants `ailists_#upd.cfg` and `ailists_#low.cfg` replace it by date [C: 04].
- **Spec status and readers.** Spec 🟢 (`map/lists.md`). Parser: `crates/opts-omsi-map/src/formats/map/lists.rs` [K] and `crates/opts-omsi-ailist/src/legacy.rs:9` for the legacy syntax [K].
- **Census.** 151 files [C: 01 and 04].
- **Open.** Q-R06 (do the 79 stale lines skip an entry or the group?) ❓. Q-L02 (how the `_#low` and `_#upd` variants are selected) 🟡. Q-L03 (default weight; ≈100 % share from the wiki, exact default ❓). Q-L07 (legacy `0` and `-1`).

<a id="unsched"></a>

### `unsched_vehgroups.txt`, `unsched_trafficdens.txt`

- **Spec page.** [`map/lists.md`](../../src/formats/map/lists.md)

- **Purpose.** `unsched_vehgroups.txt`: which AI groups take part in unscheduled traffic. `unsched_trafficdens.txt`: the day-time density curve per group. [H] (`map/lists.md`)
- **Looks like.** Plain text, one group or curve per line. [H]
- **Holds.** Group names and density values. [H]
- **Needs.** The AI group names in `ailists.cfg`. [H]
- **Spec status and readers.** Spec 🟢 (`lists.md`). Parsers: `crates/opts-omsi-map/src/formats/map/lists.rs:107` (`parse_unsched_vehgroups`) and `crates/opts-omsi-map/src/formats/map/lists/density.rs:89` (`parse_unsched_trafficdens`) [K].
- **Census.** 30 and 193 files, per the spec's table [C: lists.md; scan date per page]. Not in 01 separately (`.txt` 10,856 in total).
- **Open.** None blocking. ❓ Q-KB08 for the groups they name, not traced in this pass.

<a id="map-lists"></a>

### `parklist_p.txt`, `humans.txt`, `drivers.txt`

- **Spec page.** [`map/lists.md`](../../src/formats/map/lists.md)

- **Purpose.** `parklist_p.txt`: the `.sco` objects of a map's parked vehicles. `humans.txt` and `drivers.txt`: the `.hum` files of a map's pedestrians and drivers. [C: 04 table rows; H: lists.md]
- **Looks like.** One path per line. [H] (lists.md)
- **Holds.** Path lines. [H]
- **Needs.** Root-relative paths. `parklist_p.txt`: 625 of 625 `.sco` resolve; `humans.txt`: 692 of 692 and `drivers.txt`: 108 of 108 `.hum` resolve [C: 04].
- **Spec status and readers.** Spec 🟢 (`lists.md`). Reader not traced to the line in this pass: ❓ Q-KB08.
- **Census.** Not in 01 separately.
- **Open.** Q-L06 (is the `.sco` picked uniformly; what are `_1` and `_2`) 🟢 Low. Q-KB08.

<a id="chrono-cfg"></a>

### `Chrono.cfg`

- **Spec page.** [`map/chrono.md`](../../src/formats/map/chrono.md)

- **Purpose.** Marks one dated overlay on a map (a chrono entry), stored in `maps/<Map>/Chrono/<NNNN_Name>/`. From its start date to its end date it changes timetables, tiles, AI lists and passenger density. [C: `map/chrono.md`, scan of 2026-10-17: 22 maps, 494 entries; not tested in OMSI]
- **Looks like.** Plain cp1252 text: `[startdate]` and `[enddate]` (yyyymmdd), `[name]`, `[description]`…`[end]`, `[deactivate_lines]`, `[ticketpack]` (may repeat), `[moneysystem]`. [C: chrono.md, keyword list]
- **Holds.** The dates, name, description, ticket pack, money system and lines to deactivate. [C]
- **Needs.** `.otp` and money system folders named inside it, and `Chrono_<LANG>.dsc` for the description ([`.dsc`](#dsc)). [H]
- **Spec status and readers.** Spec 🟢 "Implemented — semantics measured on the corpus; not tested in OMSI" (`map/chrono.md`). Parser: `crates/opts-omsi-map/src/formats/chrono/` (`entry/scan.rs:68` reads the `.dsc` suffix) [K].
- **Census.** Not in 01 separately. 01 lists 18 `.chronoterrrelevant` marker files [C: 01].
- **Open.** The overlay merge rule is settled by the corpus (Q-CH03, resolved). ❓ The behaviour in OMSI has not been tested (page status).
- **Not to be confused with.** The Rust `chrono` crate. The strategy's one-entry rule (§5.4) applies: this is the OMSI overlay; the crate is not used by the file type.

<a id="dsc"></a>

### `.dsc`

- **Spec page.** [`map/global-cfg.md`](../../src/formats/map/global-cfg.md)

- **Purpose.** A localised description: a name and short text for a map, a chrono entry, a weather preset or a situation, in one file per language. [H] (`map/global-cfg.md`, `text/environment.md`)
- **Looks like.** Text, named `<Name>_<LANG>.dsc`. Language codes DEU, ENG, FRA, HUN, POL. [C: 01; 45 files in `Weather/` for 9 presets]
- **Holds.** Name and description. [H]
- **Needs.** A file of the same name for another language, else English, else the name in its `.owt` [K: `crates/opts-omsi-weather/src/folder.rs:72`].
- **Spec status and readers.** Spec 🟡 (`global-cfg.md`, `environment.md`, `misc-types.md`). Readers: `crates/opts-omsi-weather/src/folder.rs:22` (parses `<Name>_<LANG>.dsc`) and `crates/opts-omsi-map/src/formats/chrono/entry/scan.rs:68` [K, 2026-11-27].
- **Census.** 943 files, 677.6 KiB [C: 01]. 02 gives 935 (2026-10-04).
- **Open.** The strategy (§9.2) and 02 (mismatch 8) say `.dsc` has no reader. This grep finds two. Recorded as a disagreement; see the final section.

---

## Timetables

<a id="ttl"></a>

### `.ttl`

- **Spec page.** [`text/timetable.md`](../../src/formats/text/timetable.md)

- **Purpose.** A timetable line file: the tours of one line, each a list of runs, with the trip file and start minute. [H] (`text/timetable.md`, Overview)
- **Looks like.** A banner (`Time Table Line File`, `Created with Omsi Version 2.3.004`, a date), then records. A record is a keyword in brackets, for example `[addtrip]`, followed by parameter lines. [H]
- **Holds.** Line tours and runs. [H]
- **Needs.** `.ttp` trip files named by the line; station ids from `Busstops.cfg`. [H]
- **Spec status and readers.** Spec 🟡 "read from the corpus (46 maps, 2026-10-19)" (`text/timetable.md`); `map/timetables.md` 🟡. Parser: `crates/opts-omsi-timetable/src/line.rs:42` (`parse_line`) and `load.rs:55` [K].
- **Census.** 1,620 files, 25.0 MiB [C: 01].
- **Open.** Q-T01 (profile semantics, 🔴 High) ❓. Q-T02 (station indices 0- or 1-based, 🔴 High) ❓. Q-T03 (`[newtour]` third line, `[addtrip]` second line) ❓.
- **Not to be confused with.** The OMSI **Line** is a timetable line. The strategy's Route is the OPTS lane path, not this.

<a id="ttp"></a>

### `.ttp`

- **Spec page.** [`text/timetable.md`](../../src/formats/text/timetable.md)

- **Purpose.** A trip template: the stations of a run and its timing profiles. A trip is a template, not one journey; one journey is a **run** in a line's **tour** (`text/timetable.md`, lines 22–23) [C: 03 §2]. [H]
- **Looks like.** Banner and bracketed records, like `.ttl`. [H]
- **Holds.** Station list and profile times. [H]
- **Needs.** Station ids from `Busstops.cfg`; the `.ttl` that names it. [H]
- **Spec status and readers.** Spec 🟡 (`text/timetable.md`, `map/timetables.md`). Parser: `crates/opts-omsi-timetable/src/trip.rs:51` (`parse_trip`) and `load.rs:56` [K].
- **Census.** 12,144 files, 18.9 MiB [C: 01]. The spec's sample is not counted here.
- **Open.** Q-T01, Q-T02 (🔴 High) ❓. Q-T04 (`[track_entry]` and `[StnLink_entry]`).
- **Not to be confused with.** **Trip** in general speech (one journey). In OMSI the file is a template and the journey is a run. Strategy §5.4: Trip (template), Run (instance), Tour (sequence of runs).

<a id="ttr"></a>

### `.ttr`

- **Spec page.** [`text/timetable.md`](../../src/formats/text/timetable.md)

- **Purpose.** A track file (rail): track entries. Not used by buses. [H] (`text/timetable.md`)
- **Looks like.** Banner and bracketed records. [H]
- **Holds.** Track entries. [H]
- **Needs.** Line and stop ids. ❓ (not stated in the spec's table)
- **Spec status and readers.** Spec 🟡. Parser: `crates/opts-omsi-timetable/src/track.rs:17` (`parse_track`) and `load.rs:60` [K].
- **Census.** 7,232 files, 93.8 MiB [C: 01].
- **Open.** Q-T04 ❓.

<a id="busstops-cfg"></a>

### `Busstops.cfg`

- **Spec page.** [`text/timetable.md`](../../src/formats/text/timetable.md)

- **Purpose.** The stop list of a map: station id to name. One per map. [H] (`text/timetable.md`)
- **Looks like.** Records keyed by station id. [H]
- **Holds.** Station ids and names. [H]
- **Needs.** Referenced by `.ttl` and `.ttp` station ids. The `<ID code>` for bus-stop objects in tiles is resolved through the `.map` format: open (Q-T08). [H]
- **Spec status and readers.** Spec 🟡 (`text/timetable.md`). Parser: `crates/opts-omsi-timetable/src/busstops.rs:25` (`parse_busstops`) [K].
- **Census.** Not in 01 separately. The spec says one per map.
- **Open.** Q-T08 🟡 ❓.

<a id="stnlinks-cfg"></a>

### `StnLinks.cfg`

- **Spec page.** [`text/timetable.md`](../../src/formats/text/timetable.md)

- **Purpose.** Station links: from station, to station, length and the path pieces between them. [H] (`text/timetable.md`)
- **Looks like.** Records of four floats and ids. [H]
- **Holds.** Links. [H]
- **Needs.** Station ids from `Busstops.cfg`. [H]
- **Spec status and readers.** Spec 🟡. Parser: `crates/opts-omsi-timetable/src/stn_links.rs` [K].
- **Census.** The spec gives 46 files, 22 with links (2026-10-19). Not in 01 separately.
- **Open.** Q-T05 (the four floats) 🟡 ❓.

---

## Money, tickets, fonts, language

<a id="otp"></a>

### `.otp`

- **Spec page.** [`text/ticketpacks.md`](../../src/formats/text/ticketpacks.md)

- **Purpose.** A ticket pack: the ticket types, prices, ticket meshes and voices for one map and era. [H] (`text/ticketpacks.md`; `text/misc-types.md`, `.otp`)
- **Looks like.** Keyword text: probabilities, `[ticket]`, `[ticket_2]`, `[voicepath]`. Encoding CP1252 or UTF-8. [H]
- **Holds.** Tickets and prices. [H]
- **Needs.** `[voicepath]` names a voice folder at the install root (29 of 29 in the spec) [C: spec]. The map selects the pack with `[ticketpack]` in [`global.cfg`](#global-cfg) (46 of 47 resolve [C: 04]).
- **Spec status and readers.** Spec 🟡 (`ticketpacks.md`). Parser: `crates/opts-omsi-text/src/formats/ticketpack/` [K].
- **Census.** 67 files, 162.7 KiB [C: 01]. misc-types gives 59; `ticketpacks.md` gives 56 (2026-10-04 and other dates).
- **Open.** Q-TP01 (how voice numbers are chosen) 🟡, Q-TP02 (27 `.otp` without `[voicepath]`) 🟡, Q-TP03 (`.alt` voices) 🟢.

<a id="money"></a>

### Money system

- **Spec page.** [`text/money.md`](../../src/formats/text/money.md)

- **Purpose.** The currency a map uses: coins and banknotes, each with a value and a 3D model. Passengers pay with them; the driver returns change. [H] (`text/money.md`)
- **Looks like.** Keyword text (`.cfg`) plus `.o3d` models and textures in a folder named for the currency (for example `Gladbeck_Euro`, `DBC_Dollar`). [C: money.md, 55 `.cfg` and 246 `.o3d`]
- **Holds.** Coin and bill values, models. [H]
- **Needs.** `[moneysystem]` in [`global.cfg`](#global-cfg) or in a chrono's `Chrono.cfg`. [H] (money.md)
- **Spec status and readers.** Spec 🟢 "grammar complete; change-making logic ❓" (`text/money.md`). Parser: `crates/opts-omsi-text/src/formats/money/` [K].
- **Census.** 25 folders in `Money/` [C: 01].
- **Open.** Q-MN02 (exact comparison) 🟡. Q-MN03 (values outside 5, 10, 20) 🟢. Q-MN04 (change composition rule) 🟡. These are not in the blocking list.

<a id="oft"></a>

### `.oft`

- **Spec page.** [`text/fonts.md`](../../src/formats/text/fonts.md)

- **Purpose.** A bitmap font definition: where each character sits in a bitmap. A font is a pair of bitmaps plus an `.oft`. [H] (`text/fonts.md`; `text/misc-types.md`, `.oft`)
- **Looks like.** Keyword text. Encoding CP1252, UTF-8 or UTF-16LE per file. [C]
- **Holds.** Glyph positions and sizes. [H]
- **Needs.** The bitmap glyph sheets beside it (`.bmp`). 01 counts 1,029 `.bmp` glyph sheets in `Fonts/` (about 811 MB) [C: 01].
- **Spec status and readers.** Spec 🟡 (`text/fonts.md`). Parser: `crates/opts-omsi-text/src/formats/oft.rs` [K]. `crates/opts-bevy/src/text_texture/files.rs` also names `.oft` [K].
- **Census.** 1,062 files, 2.5 MiB [C: 01]. 01's `Fonts/` text gives 1,061 `.oft` in the same tree. That is a difference inside 01 (ISS-107 class).
- **Open.** Q-FN01 (same-named fonts: which one wins), Q-FN02 (which folders are scanned, including add-ons), Q-FN03 (mismatched bitmap sizes). All 🟡 or 🟢 in the page. The registry is inferred ❓.

<a id="olf"></a>

### `.olf`

- **Spec page.** [`text/misc-types.md`](../../src/formats/text/misc-types.md)

- **Purpose.** A language string table: the UI strings for one language. [H] (`text/misc-types.md`, `.olf`)
- **Looks like.** Not keyword based. Line 1 is the language code (for example `DEU`). Then one entry per line: a key, a tab, and the text. [H] Encoding: UTF-16LE in 21 files, CP1252 in 14, UTF-8 in 7 [H: misc-types].
- **Holds.** Key and text pairs. [H]
- **Needs.** The language code. Six codes in the install: DEU, ENG, FRA, HUN, POL (8 files each) and RUH (2 files) [C: 01]. Whether the RUH pack is complete is open (Q-I08).
- **Spec status and readers.** Spec 🟡 (misc-types). No format reader; `crates/opts-catalogue/src/extract/refs.rs` classifies it by extension only [K].
- **Census.** 42 files, 376.8 KiB [C: 01].
- **Open.** Q-I08 (RUH completeness) ❓. ISS-104.

<a id="oop"></a>

### `.oop`

- **Spec page.** [`text/misc-types.md`](../../src/formats/text/misc-types.md)

- **Purpose.** An engine option preset: graphics and performance profiles, one keyword per setting. [H] (`text/misc-types.md`, `.oop`)
- **Looks like.** Keyword lines under comment banners. Keywords include `[maxFPS]`, `[texture]`, `[shadow_stencil]`. [H]
- **Holds.** Settings. [H]
- **Needs.** Not needed for rendering (misc-types). [H]
- **Spec status and readers.** Spec 🟡 (misc-types). No format reader; `crates/opts-catalogue/src/extract/refs.rs` by extension only [K]. ISS-104.
- **Census.** 75 files, 115.0 KiB [C: 01], in `option_presets/`.
- **Open.** ISS-104.
- **Not to be confused with.** `options.cfg`, the engine's last-used state ([below](#options-cfg)).

---

## Sound

<a id="wav"></a>

### `.wav`

- **Spec page.** [`wav.md`](../../src/formats/wav.md)

- **Purpose.** A sound sample. OMSI's `.wav` files are ordinary RIFF/WAVE; OMSI adds no container of its own. [C: `wav.md`, RIFF walk over the 42,375 files of the spec's scan]
- **Looks like.** Binary RIFF. Variants: mono, stereo, 32-bit float, 8, 16 and 24-bit PCM. Rates from 4 kHz to 96 kHz; lengths up to 9 minutes. [C: wav.md; Q-WAV05]. Truncated `data` chunks occur in 152 files; some RIFF files start with a non-`fmt ` chunk in 79 (Q-WAV03). [C]
- **Holds.** Audio samples. Five `ibisplus_abfahrt.wav` files may contain MPEG data (Q-WAV01). [H]
- **Needs.** A sound cfg names the sample: `[sound]` and `[loopsound]` relative to the cfg folder (98.8 % resolve; 3 need the vehicle's `Sound\`) [C: 04]. The spec's wav page lists four bases (cfg folder, its `Sound\`, the vehicle's `Sound\`, and `..\`) [H: wav.md]. The code's `find_sound_file` tries the cfg folder and then `Sounds\` with the base name only, and never the vehicle's `Sound\` [K: `crates/opts-world-load/src/job/lookup/files.rs:68`; C: 04 row 3].
- **Spec status and readers.** Spec 🟡 Draft ("container usage corpus-verified; playback semantics unverified", `wav.md`). Readers: `crates/opts-wav/` (the crate, re-exported by the facade) [K], and `find_sound_file` [K].
- **Census.** 45,618 files, 29.2 GiB [C: 01]. The spec's count is 42,375 (2026-10-04 scan). ISS-107 class.
- **Open.** Q-WAV01 (MPEG in `.wav`, 🟡), Q-WAV02 (stereo `[3d]` spatialisation, 🟡), Q-WAV04 (2,611 unresolved scenery sound references, 🟢), Q-R04 ❓ (`Sound\` as base). Q-WAV05 and Q-WAV06 🟢.

<a id="mp3"></a>

### `.mp3`

- **Spec page.** None (see the entry).

- **Purpose.** Unknown. The install has 18 files; the inventory says they are "referenced like WAV". That is not evidence that OMSI loads them [02 §Uncovered types; strategy §8.2].
- **Looks like.** MP3. [C: 01 extension census]
- **Holds.** Audio. ❓ Q-KB07.
- **Needs.** Unknown. ❓.
- **Spec status and readers.** No spec page. No reader: `"mp3"` literal not in `crates/` [K]. ISS-102. Status: 🔴 Not specified.
- **Census.** 18 files, 627.1 KiB [C: 01].
- **Open.** Strategy §8.2 "`.mp3` Does OMSI read `.mp3` at all?" (blocking for an `.mp3` entry). ISS-102.

<a id="wavx"></a>

### `.wavx`

- **Spec page.** [`wav.md`](../../src/formats/wav.md)

- **Purpose.** A WAV with an odd extension: a variant or a disabled copy. ❓ Q-KB07. [H] (`wav.md`, Observations; 02 §Uncovered types item 7)
- **Looks like.** Not described beyond the spec's note. ❓
- **Holds.** Audio ❓.
- **Needs.** ❓.
- **Spec status and readers.** Mentioned in `wav.md` only. No reader [K].
- **Census.** 1 file, 258.2 KiB [C: 01].
- **Open.** Q-KB07.

---

## Scripts and variable lists

<a id="osc"></a>

### `.osc`

- **Spec page.** [`text/vehicles/osc.md`](../../src/formats/text/vehicles/osc.md)

- **Purpose.** Vehicle logic: engine, gearbox, brakes, doors, lights, IBIS, destination displays, collisions. Written in a small stack-based postfix (RPN) language. [H] (`text/vehicles/osc.md`, Overview)
- **Looks like.** Text, CP1252, CRLF. No variable declaration; no function-call syntax. Every line is an expression that pushes to or pops from an evaluation stack. [H] (osc.md). Scripts own `{init}` and `{frame}` blocks; the main script calls the others through macros.
- **Holds.** Logic per vehicle subsystem. One vehicle has a set of up to a few dozen scripts, one per subsystem: the script set [H: `text/vehicles/script-sets.md`]. Script text is not reproduced here.
- **Needs.** Listed in `.bus` `[script]` (27,640 of 27,642 resolve) and `.sco` `[script]` (2,907 of 2,919) [C: 04]. Each script usually has a `*_varlist.txt` and a `*_constfile.txt` beside it [C: gap-analysis.md, 4,783 `.osc` in 388 vehicles, vehicles only]. Engine names come from the predefined lists ([`program/*.txt`](#program-lists)).
- **Spec status and readers.** Spec 🟢 "Specified" (`osc.md`, corrected 2026-10-16). The metadata names `opts_sim::script`; there is no `opts_core::formats::osc`. Readers: `crates/opts-sim/src/script/` (lexer, compiler, VM) [K: `callbacks.rs`, `compiler.rs`, `inputs.rs`, 2026-11-27].
- **Census.** 6,200 files, 89.0 MiB [C: 01]. 02 and the predefined-variables page give 5,821 (2026-10-04). The two differ (ISS-107 class).
- **Open.** Q-OSC-001 (complete operator list), Q-OSC-002 (registers block-local?), Q-OSC-003 (stack effects of the `$` family, open per strategy §8.2 "Q-OSC-003"), Q-OSC-006 (does `$msg` pop its string) 🟡, Q-OSC-007 (does `(T.L.name)` run the vehicle's trigger) 🟡, Q-OSC-008 (`(T.S.name)` unexplained) ⚪, Q-OSC-009 ⚪. Corpus coverage of the parser is not checked here (strategy §8.2).
- **Not to be confused with.** **Event.** In OMSI, an event is a trigger a script raises, `(T.L.name)`. In Rust, `Event` is a Bevy type. The strategy (§5.4) gives two entries.

<a id="varlist"></a>

### `*_varlist.txt`, `*_stringvarlist.txt`

- **Spec page.** [`text/vehicles/varnamelist.md`](../../src/formats/text/vehicles/varnamelist.md)

- **Purpose.** The names of script variables a vehicle's `.osc` scripts may use. `*_varlist.txt` declares float variables. `*_stringvarlist.txt` declares string variables used by the `$` operators. [H] (`text/vehicles/varnamelist.md`)
- **Looks like.** Plain text, one name per line. The whole trimmed line is the identifier. Windows-1252, CRLF. [H] (varnamelist.md, One name per line)
- **Holds.** Names only; no values or types. Position in the list (ignoring blanks) is the variable index. [H]
- **Needs.** Listed in `.bus` `[varnamelist]` and `[stringvarnamelist]` (30,753 of 30,757 and 6,352 of 6,364 resolve) [C: 04]. Sound and `.sco` files use them too [H: sound_cfg.md; sco.md].
- **Spec status and readers.** Spec 🟢 (`varnamelist.md`). Parser: `crates/opts-omsi-text/src/formats/varlist.rs` [K]. Consumers per 02: `opts-sim`, `opts-repaints`.
- **Census.** Part of the 10,856 `.txt` files [C: 01]; not split by name.
- **Open.** Q-VNL-001 (are blank lines skipped or unnamed slots?) ❓ "Needs confirmation".

<a id="constfile"></a>

### `*_constfile.txt`

- **Spec page.** [`text/vehicles/const.md`](../../src/formats/text/vehicles/const.md)

- **Purpose.** Tuning values for a vehicle's scripts: blink timings, bulb wattages, damper curves, gear ratios. Scripts read them and never write them. [H] (`text/vehicles/const.md`)
- **Looks like.** Plain text. Keywords `[const]` (two parameters: a name and a value) and `[newcurve]` (a name, then `[pnt]` lines describing a piecewise-linear curve). Windows-1252, CRLF. [H]
- **Holds.** Scalar constants and curves. [H]
- **Needs.** Listed in `.bus` `[constfile]` (19,510 of 19,530 resolve) [C: 04]; `.sco` `[constfile]` similarly [H: sco.md].
- **Spec status and readers.** Spec 🟢 (`const.md`). Parser: `crates/opts-omsi-text/src/formats/constfile.rs` [K]. The spec's module name `opts_core::formats::constfile` is drifted (02).
- **Census.** Part of the `.txt` total [C: 01].
- **Open.** Q-CST-001 (curve ends held or extrapolated; held assumed) ❓. Q-CST-002 (override order; last wins assumed) ❓. Q-CST-003 (string constants; none in samples).

<a id="program-lists"></a>

### `program/*.txt`, `callbacklist_*.txt` (engine vocabulary lists)

- **Spec page.** [`text/vehicles/predefined-variables.md`](../../src/formats/text/vehicles/predefined-variables.md)

- **Purpose.** The lists that name what the engine provides to scripts: predefined variables per object class, callbacks, and a short description of the script code. [H] (`text/vehicles/predefined-variables.md`; `text/vehicles/callbacks.md`)
- **Looks like.** Plain text lists, ASCII or CP1252. [H]
- **Holds.** Variable names and callback names. Meanings are largely inferred (the page's status). ❓ Q-PV02.
- **Needs.** Scripts may use any name listed here without declaring it. Other names must be declared in a varlist. [H]
- **Spec status and readers.** Spec 🟡 (`predefined-variables.md`; `callbacks.md`). The spec's location is `program/`. The page's metadata names `opts_core::formats::osc::predefined`, which does not exist (02). Reader not traced in this pass.
- **Census.** `program/`: 10 files; `Scripts/`: 32 files, including `callbacklist_*.txt` and `varlist_*.txt` [C: 01]. The spec puts the callback lists in `program/`; 01 puts them in `Scripts/`. The location is not settled (Q-KB12).
- **Open.** Q-PV01 (argument lists of each callback, 🔴 High) ❓. Q-PV02, Q-PV03 ❓. Q-KB12.

---

## Weather, environment and configuration

<a id="envir-cfg"></a>

### `envir.cfg`

- **Spec page.** [`text/environment.md`](../../src/formats/text/environment.md)

- **Purpose.** Environment parameters: the sky texture set by time of day, twilight angles, and the colour of the three light sources (direct sun, secondary sky light, scattered light). [H] (01, Install-level files)
- **Looks like.** 214 lines of bracketed sections (`[sky_textures]`, `[twilight_start_end]`), German comments, single-byte legacy encoding (not UTF-8). [H] (01)
- **Holds.** Sky and light settings. [H]
- **Needs.** The sky textures it names. ❓ (not traced)
- **Spec status and readers.** Spec ✅ partly: `text/environment.md` marks `.owt`, `clouds.cfg` and `.dsc` as parsed, but leaves `[groundwet]`, `[precip]` values 3 to 5 and `[press]` unknown. Parser: `crates/opts-omsi-text/src/formats/envir.rs` [K].
- **Census.** 1 file at the install root [C: 01].
- **Open.** The unknown fields named in environment.md ❓.

<a id="owt"></a>

### `.owt`

- **Spec page.** [`text/environment.md`](../../src/formats/text/environment.md)

- **Purpose.** A weather preset: fog, wind, temperature, pressure, clouds and precipitation. [H] (01; `text/environment.md`)
- **Looks like.** Single-byte text with German characters, bracketed sections. Corrected field readings: `[wind]` is direction then speed; `[temp]` is temperature then dew point; `[fog]` is visibility in metres then fog-layer thickness; `[precip]` starts with the type (0 none, 1 rain, 2 snow). [C: `text/misc-types.md`, `.owt`]
- **Holds.** Weather values. [H]
- **Needs.** `Weather/clouds.cfg` (cloud catalogue) and `Weather/ICAO.txt` (airports) [H: environment.md; 01]. The `.dsc` description for each language [H].
- **Spec status and readers.** Spec ✅ (`environment.md`; the marker is not the standard one, 02). Reader: `crates/opts-omsi-weather/src/folder.rs:137` (`.ends_with(".owt")`) and `parse.rs` [K].
- **Census.** 86 files, 64.0 KiB [C: 01]. 9 are in `Weather/`. misc-types gives 84 and 02 gives 80.
- **Open.** Q-I02 (`laststn.osn.owt` against `Weather/*.owt`, not blocking) ❓.

<a id="options-cfg"></a>

### `options.cfg`

- **Spec page.** [`text/engine-config.md`](../../src/formats/text/engine-config.md)

- **Purpose.** The engine's options and last-used state: last map, last driver profile, last weather station, flags for collisions, wear and ticket selling, font, and an internet radio stream. Rewritten by the game. [H] (01, Install-level files)
- **Looks like.** 151 lines, rewritten by the game [H] (01). Encoding UTF-8 or ASCII per engine-config.md [C: spec].
- **Holds.** The settings above. The radio URL is a personal setting and is not reproduced here. [H]
- **Needs.** The `global.cfg` path of the last map. [H]
- **Spec status and readers.** Spec 🟡 (`engine-config.md`). The page's metadata says `options.cfg` is not yet parsed. The code says the same [K: `crates/opts-omsi-text/src/formats/engine_config.rs:6`].
- **Census.** 1 file [C: 01]. Last written 2026-11-17 (01).
- **Open.** Q-I01 (version) is settled as engine build 2.3.004 in report 06 (`06-omsi-version.md`); the options file itself gives no version. [H]

<a id="input-cfg"></a>

### `keyboard.cfg`, `gamectrler.cfg`

- **Spec page.** [`text/engine-config.md`](../../src/formats/text/engine-config.md)

- **Purpose.** The user's key bindings (`keyboard.cfg`, `keyboard_reset.cfg`) and game-controller mappings (`gamectrler.cfg`). They bind keys to the same trigger names scripts define. [C: `text/engine-config.md`; H: 01 (Inputs/)]
- **Looks like.** Keyword text, UTF-8 or ASCII. [C: engine-config.md encoding row]
- **Holds.** Bindings. Machine-specific values are described structurally only. [C]
- **Needs.** Script trigger names. [H: engine-config.md]
- **Spec status and readers.** Spec 🟡 (`engine-config.md`; one field calibrated against the manual). Reader: `KeyboardConfig::parse` in `crates/opts-omsi-text/src/formats/engine_config.rs:56,65` [K]. `gamectrler.cfg` is not parsed [K: same file, line 6].
- **Census.** `Inputs/` holds 5 files including `.kyb` [C: 01].
- **Open.** None in the page that block the grammar.

<a id="kyb"></a>

### `.kyb`

- **Spec page.** [`kyb.md`](../../src/formats/kyb.md)

- **Purpose.** A key name table: a numeric index to a display name, one file per interface language. [H] (stub `kyb.md`)
- **Looks like.** 131 lines of `<index><TAB><name>`, starting at index 0. Names are localised; the German file uses `ß` and `´` where the English uses `-` and `=`. [H] (stub)
- **Holds.** Key names. [H]
- **Needs.** Next to `keyboard.cfg` in `Inputs/`. [H]
- **Spec status and readers.** Stub 🟡. No format reader; `crates/opts-catalogue/src/extract/refs.rs` classifies it by extension [K].
- **Census.** 2 files, 2.6 KiB [C: 01] (`DEU.kyb`, `ENG.kyb`).
- **Open.** Q-KB11 (where the key names shown on the controls screen come from) ❓.

<a id="opl"></a>

### `.opl`

- **Spec page.** [`text/opl.md`](../../src/formats/text/opl.md)

- **Purpose.** A plain-text declaration of the variables a native plug-in adds to the script system. Next to each plug-in library. [H] (`text/opl.md`)
- **Looks like.** Text, CRLF. [C: opl.md encoding row]
- **Holds.** Variable declarations. [H]
- **Needs.** The plug-in library beside it (`plugins/GPM.dll`, not analysed by project policy, [ADR-0002](../../src/adr/0002-clean-room-policy.md)). [H]
- **Spec status and readers.** Spec 🟡 "single sample". Its metadata names `opts_core::formats::opl`, which does not exist [02 mismatch 5]. No reader: `opl` literal not in `crates/` [K].
- **Census.** 1 file, `plugins/GPM.opl` [C: 01].
- **Open.** None recorded. This is a single-sample spec.
- **Not to be confused with.** A Bevy **plugin** (strategy §5.4 gives two entries).

<a id="kennz"></a>

### `.kennz`

- **Spec page.** [`kennz.md`](../../src/formats/kennz.md)

- **Purpose.** Licence-plate records for two motorcycle packs. Purpose of each field ❓ Q-KB09. [H] (stub `kennz.md`)
- **Looks like.** 13 records, constant line length, CR LF. Each line starts with four non-text bytes, then a number and a letter code. [H] (stub)
- **Holds.** Plate records. [H] (stub)
- **Needs.** Not traced.
- **Spec status and readers.** Stub 🟡. No reader [K].
- **Census.** 2 files, 412 bytes [C: 01] (`Vehicles/VA_Motorrad_Wien_1` and `_2`).
- **Open.** Q-KB09.

<a id="dat"></a>

### `.dat`

- **Spec page.** [`dat.md`](../../src/formats/dat.md)

- **Purpose.** A plain table of stars for the night sky, probably `helper/stars.dat`. ❓ Q-KB10. [H] (stub `dat.md`)
- **Looks like.** Four tab-separated columns, one row per star; 5,079 rows in the stub's file. [H] (stub)
- **Holds.** Star positions and magnitudes. ❓ (not described per column in this page).
- **Needs.** None stated.
- **Spec status and readers.** Stub 🟡. No reader [K].
- **Census.** 5 files, 494.1 KiB [C: 01]. The stub describes only `helper/stars.dat`. The other four `.dat` files are not described in any report. Q-KB10.
- **Open.** Q-KB10.

<a id="html"></a>

### `.html`

- **Spec page.** [`html.md`](../../src/formats/html.md)

- **Purpose.** Localised tutorial text, scenario menu texts and documentation pages. [H] (stub `html.md`)
- **Looks like.** Minimal HTML pages: a head with a content-type meta tag, a small inline style, and one or two sentences in the body. Charset mostly ISO-8859-1. [H] (stub; `html.md` encoding row)
- **Holds.** Text. [H]
- **Needs.** The tutorial number chooses the page at run time (unknown ❓; the stub says so).
- **Spec status and readers.** Stub 🟡. No reader [K].
- **Census.** 1,318 files, 2.8 MiB [C: 01], of which 1,160 are in `Tutorials/`. The stub gives 1,317.
- **Open.** The run-time choice of tutorial page ❓ (stub).

<a id="cfg"></a>

### `.cfg` (generic)

- **Spec page.** [`text/cfg.md`](../../src/formats/text/cfg.md)

- **Purpose.** A hub. `.cfg` is a generic configuration extension used by several subsystems. Each sub-type has its own grammar, and each has its own entry or page. [C: `text/cfg.md`, Hub]
- **Looks like.** Depends on the sub-type. Keyword text is the common form.
- **Holds.** See the sub-type entries: [`model.cfg`](#model-cfg), [`paths.cfg`](#paths-cfg), [`passengercabin.cfg`](#passengercabin-cfg), [`sound.cfg`](#sound-cfg), [`ailists.cfg`](#ailists-cfg), [`global.cfg`](#global-cfg), [`envir.cfg`](#envir-cfg), [`Chrono.cfg`](#chrono-cfg), [`Busstops.cfg`](#busstops-cfg), [`StnLinks.cfg`](#stnlinks-cfg), [`<texture>.cfg`](#texture-cfg), and the money `.cfg`s.
- **Needs.** Per sub-type.
- **Spec status and readers.** Hub 🟡 (`text/cfg.md`). Readers per sub-type [K, see each entry].
- **Census.** 22,874 files, 185.0 MiB [C: 01]. This number includes every `.cfg` in the install; it is not a count of one type.

---

<a id="non-omsi-and-unspecified-files"></a>

## Non-OMSI and unspecified files

These are present in the install and in 01's census. They are not OMSI file types in the spec sense, and no entry above reads them. Counts are from 01 [C, 2026-11-27].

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

These are new Q-IDs from the writing pass. They are not in the strategy's §8.2 table. The owner should ratify them or merge them.

| ID | Question | Entry | Blocking? |
| :--- | :--- | :--- | :---: |
| Q-KB01 | What is the `.itx` for: advertising-texture downloads, as the stub suggests? | `.itx` | Not blocking |
| Q-KB02 | What do the dates in `.ipr` record: last modified per URL? | `.ipr` | Not blocking |
| Q-KB03 | What does OMSI do with the alpha variant `.sichtbar` and `.unsichtbar`? | `.sichtbar` | Not blocking |
| Q-KB04 | Does OMSI read `.xsli` at all? | `.xsli` | Not blocking |
| Q-KB05 | Does OMSI skip a `.off` file in the `*.cti` search, as the in-file rule implies? | `.off` | Not blocking |
| Q-KB06 | What is in a `.rpc` template set, and which tool reads it? | `.rpc` | Not blocking |
| Q-KB07 | What are `.mp3` and `.wavx` used for; does OMSI load them? (see ISS-102 for `.mp3`) | `.mp3`, `.wavx` | Blocking for `.mp3` |
| Q-KB08 | Which code reads `parklist_p.txt`, `humans.txt`, `drivers.txt`, and which lists do `unsched_*` name? | map lists | Not blocking |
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
2. Texture fallback: spec says only `.bmp` falls back to `.dds`; code tries `dds`, `bmp`, `tga`, `png`, `jpg` (`texture_load.rs:79`) and then a name search (ISS-100).
3. Texture fallback list omits `.jpeg`, which the spec's census lists (15 files).
4. `.surf`: spec says BMP image beside a texture (tiles.md, misc-types); code says grey height map (`opts-road-surf/src/lib.rs:1-2`).
5. `.sco` `[mesh]` base: `sco.md` overview says `model\`; its `[mesh]` row gives no rule; 04 row 7 says code tries `model\` first.
6. Sound base: `wav.md` lists four bases; code tries the cfg folder and `Sounds\` only (04 row 3, ISS-100 class).
7. `model.cfg` `[mesh]` base: spec says `model\`; install says config folder for 97.4 % (ISS-099).
8. Tile count: spec 11,471 of 16,639 (Q-G04); scan 14,459 of 16,523 (ISS-105).
9. `.hof`: 626 (01) against 27,729 (02). No report explains the gap (Q-KB15).
10. `.bus`: 1,497 (01 census) against 1,492 (01 content table) (ISS-107).
11. `.osc`: 6,200 (01) against 5,821 (02, `predefined-variables.md`). Dates differ.
12. `.wav`: 45,618 (01) against 42,375 (wav.md). Dates differ.
13. `.rdy`: 8,198 (01) against 5,590 (misc-types, 02) (ISS-107).
14. `.prt`: 16,071 (01) against 13,341 `.map.prt` (tiles.md) and 13,344 (02).
15. `.terrain`: 14,974 (01) against 12,273 `.map.terrain` (tiles.md).
16. `.hole`: spec key `.o3d.hole` (147), census key `.hole` (260).
17. `.dat`: 5 files (01) against 1 described in the stub.
18. `.off`: 7 files (01) against 5 (stub, 02).
19. `.oft`: 1,062 (01 census) against 1,061 (01 content, Fonts/).
20. `.zug`: 268 (01), 245 (zug.md scan, 2026-10-15), 208 (02).
21. `.org`: 399 (01) against 385 (org.md).
22. `.cti`: 3,361 (01) against 3,152 (misc-types).
23. `.hum`: 61 (01) against 58 (humans.md, "all 58 corpus files parse").
24. `.sli`: 16,878 (01 census), 15,825 (01 under `Splines/`), 12,382 (sli.md sample).
25. Texture `.dds` header: `textures.md` says no mutation test has been run (line 19) and then cites T204 at line 52 (ISS-098).
26. Mutation Q-ID in `tiles.md`: Q-M01 is tile size there, but the strategy (§8.2) gives Q-M01 as world-space handedness; `Q-M08` is used twice in `tiles.md`.
27. Spec-status overstatement: `text/texture-cfg.md` is 🟢 but its reader uses three keywords (02 mismatch 2; ISS-103).
28. Module names: about 50 spec pages name `opts_core` (ISS-103). The names below are the real ones found by grep: `opts-omsi-binary` (`o3d`, `x`), `opts-omsi-map` (`tile`, `terrain`, `water`, `global`, `lists`, `chrono`, `osn`), `opts-omsi-vehicles` (`bus`, `hof`, `model`, `paths`, `cabin`), `opts-omsi-scenery` (`sco`, `sli`, `trains::zug`), `opts-omsi-text` (`humans`, `org`, `ticketpack`, `money`, `oft`, `cti`, `constfile`, `varlist`, `envir`, `engine_config`), `opts-omsi-timetable`, `opts-omsi-sound`, `opts-omsi-weather`, `opts-wav`, `opts-road-surf`, `opts-sim` (`script`), `opts-bevy` (`texture`), `opts-repaints`.
