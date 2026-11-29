# 04 — File Reference Graph

| Metadata | Value |
| :--- | :--- |
| **Report ID** | 04 |
| **Topic** | Which OMSI files refer to which other files, by which key, with what path rule, and how many references resolve in the installed corpus |
| **Branch** | `agent/kb-refs` (docs only, no build) |
| **Install examined** | `OMSI 2` install, read-only |
| **Status** | 🟡 Draft: counts are from one scan, see Scope and method |
| **Last Updated** | 2026-11-27 |

---

## Scope and method

**Scope.** Every "references" relation stated in the format specs under `docs/src/formats/` (the spec pages' Referenced By fields, keyword tables and cross-links, starting from [`overview.md`](../../src/formats/overview.md)). Relations are listed for maps, lists, vehicles, scenery objects, splines and sound configs. Binary internals (`.o3d` chunks, `.x` material syntax) are covered only where a reference crosses a file boundary.

**Method.**

1. Read the spec tables and collected each key that names another file. The key, the arity (how many parameter lines it takes) and the stated path base come from the spec.
2. Wrote a read-only scanner (scratch, not committed) that walks the install and, for each reference, tests existence under each candidate base. Paths are backslash-separated, Windows-style. Matching is case-insensitive, as OMSI runs on Windows. Text is decoded per file (UTF-16 with BOM, UTF-8, CP1252).
3. Counted, for each relation, how many references resolve under the base the spec states and under the alternatives. The counts are per reference line, not per distinct target. Where a relation was counted on a sample, the sample is named.
4. Compared the code's resolution rules in `crates/opts-world-load`, `crates/opts-bevy`, `crates/opts-mesh-dir`, `crates/opts-omsi-*` and `crates/opts-catalogue` (grep for keys and lookup functions, then read the lookup functions) with the spec.

**Limits.**

- Counts are from one pass over the install on 2026-11-27. Map tiles were sampled at 40 per map, scenery and vehicles were scanned in full, and model configs were sampled (300 config files for the mesh and texture rows, with the all-config figure noted separately).
- "Resolves" means that a file exists under the tested base. It does not mean that OMSI loads it. Only the bump-map and sound checks went beyond existence.
- The `.o3d` material texture rule was taken from the spec ([textures](../../src/formats/textures.md), Mutation Kit 2 test T204). It was not re-tested here.
- No file content is reproduced. Only keys, file names and counts appear in this report.

---

## Reference relations

Path rule key: **root** = relative to the OMSI install root (`OMSI 2/`); **bus folder** = relative to the folder of the `.bus`; **cfg folder** = relative to the folder of the referencing `.cfg`; **object folder** = relative to the folder of the `.sco`; **pack** = the top folder under `Sceneryobjects/`. Separators are backslashes in the data; lookups must accept `/` too and ignore case.

| From | To | Key (or section) | Path rule (spec) | Verified in install | Counts (resolved / references) |
| :--- | :--- | :--- | :--- | :---: | :--- |
| `global.cfg` | map tile `.map` | `[map]` (3 lines: x, y, file) | map folder | yes | 14,459 / 16,523 (87.5 %) |
| `global.cfg` | money `.cfg` | `[moneysystem]` | root | yes | 46 / 47 |
| `global.cfg` | ticket pack `.otp` | `[ticketpack]` | root | yes | 46 / 47 |
| `global.cfg` | texture | `[groundtex]` (2 names) | root (spec example `texture\…`) | yes | 1,453 root, 34 map-folder / 1,476 (98.4 %) |
| map folder | `ailists.cfg` (fixed name) | file name, no key | map folder; `ailists_#upd.cfg` / `_#low.cfg` are chrono variants | yes (name) | 151 files |
| `ailists.cfg` | `.bus` / `.ovh` / `.zug` | `[aigroup_2]` entry lines (tab, optional weight) | root | yes | 1,600 / 1,679 (95.3 %) |
| map folder | `.sco` | `parklist_p.txt` (one per line) | root | yes | 625 / 625 |
| map folder | `.hum` | `humans.txt`, `drivers.txt` | root | yes | 692 / 692; 108 / 108 |
| tile `.map` | `.sco` | `[object]`, field 1 | root | yes | 512,272 / 512,383 (99.98 %), sample of 40 tiles per map |
| tile `.map` | `.sli` | `[spline]`, field 1 | root | yes | 115,188 / 119,370 (96.5 %), same sample |
| `.bus` | sound `.cfg` | `[sound]` | bus folder | yes | 1,443 / 1,477 (97.7 %) |
| `.bus` | AI sound `.cfg` | `[sound_ai]` | bus folder | yes | 1,233 / 1,244 (99.1 %) |
| `.bus` | model `.cfg` | `[model]` | bus folder | yes | 1,488 / 1,493 (99.7 %) |
| `.bus` | paths `.cfg` | `[paths]` | bus folder | yes | 1,351 / 1,357 (99.6 %) |
| `.bus` | passenger cabin `.cfg` | `[passengercabin]` | bus folder | yes | 1,351 / 1,357 (99.6 %) |
| `.bus` | variable list | `[varnamelist]` (count + N lines) | bus folder | yes | 30,753 / 30,757 (99.99 %) |
| `.bus` | string variable list | `[stringvarnamelist]` (count + N) | bus folder | yes | 6,352 / 6,364 (99.8 %) |
| `.bus` | `.osc` script | `[script]` (count + N) | bus folder | yes | 27,640 / 27,642 (99.99 %) |
| `.bus` | constant file | `[constfile]` (count + N) | bus folder | yes | 19,510 / 19,530 (99.9 %) |
| `.bus` | `.org` (fleet numbers) | `[number]` | bus folder | yes | 1,103 / 1,109 (99.5 %) |
| `.bus` | registration list | `[registration_list]` | bus folder | yes | 125 / 129 (96.9 %) |
| `.bus` | coupled `.bus` / `.ovh` | `[couple_back]` (`[couple_front]` not seen) | bus folder | yes | 366 / 366 |
| `model.cfg` | `.o3d` (or `.x`) | `[mesh]` | spec: vehicle `model\` folder; **install: cfg folder** | yes, **mismatch** | cfg folder 742,971 / 762,455 (97.4 %); model folder 32,421 (4.3 %) |
| `model.cfg` | vehicle texture | `[matl_envmap]` | vehicle `Texture\` folder | yes | 9,871 / 10,200 (96.8 %), 300-config sample |
| `model.cfg` | vehicle texture | `[matl_lightmap]` | vehicle `Texture\` folder | yes | 12,473 / 12,858 (97.0 %), sample |
| `model.cfg` | vehicle texture | `[matl_nightmap]` | vehicle `Texture\` folder | yes | 9,841 / 11,032 (89.2 %), sample |
| `model.cfg` | vehicle texture | `[matl_freetex]` (texture + variable) | vehicle `Texture\` folder | yes | 2,388 / 2,537 (94.1 %), sample |
| `model.cfg` | vehicle texture | `[matl_bumpmap]` | vehicle `Texture\` folder | yes | 3,507 / 9,574 (36.6 %), all configs in `model\` folders |
| sound `.cfg` | `.wav` | `[sound]`, `[loopsound]` (name, then `[3d]`) | cfg folder (case-insensitive) | yes | 118,078 / 119,531 (98.8 %); 3 via the vehicle's `Sound\` |
| `.sco` | `.o3d` | `[mesh]`, `[collision_mesh]` | spec silent; install: `model\` sub-folder | yes | 66,915 / 72,879 (91.8 %); 12,679 / 13,794 (91.9 %) |
| `.sco` | texture | `[matl]` (texture, index) | object `texture\`, then pack `texture\`, then `Texture\` | yes | 24,687 / 29,961 (82.4 %) |
| `.sco` | `.osc` | `[script]` (count + N) | object folder (parent folder for 308) | yes | 2,907 / 2,919 (99.6 %) |
| `.sco` | sound `.cfg` | `[sound]` | object folder | yes | 336 / 351 (95.7 %) |
| `.sco` | passenger cabin `.cfg` | `[passengercabin]` | object folder | yes | 172 / 180 (95.6 %) |
| texture name (`.bmp`) | `.dds` | runtime fallback | same base name, `.dds` only (spec) | spec only | not re-tested |
| `.otp` | voice folder | `[voicepath]` | root | spec only | spec reports 29 / 29; not re-checked |
| `.hum` | `model.cfg` | `[model]` | `.hum` parent folder | spec only | not re-checked |

Notes on the table:

- `.bus` relations are counted over all 1,492 `.bus` files in the install. The row counts are per reference line.
- Two `[script]` entries start with an apostrophe (`'Script\…`). They are counted as unresolved in the table above and are a data quirk worth a test.
- `[couple_front]` does not occur in any `.bus` file in the install. The spec lists it, so the key is documented but unseen here.
- The `.wav` row counts only sound configs reached from a `.bus`. The spec's `.wav` page counts a larger set (127,122 references across all configs).

---

## Resolution statistics

**Dangling references, by kind.**

| Kind | Dangling | Pattern seen |
| :--- | ---: | :--- |
| Map tiles (`[map]`) | 2,064 (12.5 %) | Tiles listed in `global.cfg` that are not on disk. Spec Q-G04 gives 11,471 of 16,639 present; this scan gives 14,459 of 16,523 (exact-case and case-insensitive counts agree). See mismatches. |
| `ailists.cfg` vehicle lines | 79 (4.7 %) | Vehicle folder exists, file name does not (e.g. a `MB_O530_Facelift` entry naming a `.bus` the folder no longer holds). Stale entries from an older install of the map. |
| Model mesh (`[mesh]`) | 4,354 of 133,351 entries (3.3 %) in the first sample; 19,465 of 762,455 (2.6 %) in the per-bus pass | Mostly `.o3d` or `.x` names that exist nowhere under the config's folder. |
| Bump maps (`[matl_bumpmap]`) | 6,067 of 9,574 (63 %) | Names such as `bump.dds` that are absent from the vehicle's texture folders. The largest group is one vehicle family. |
| Scenery `[mesh]` | 5,964 of 72,879 (8.2 %) | Object references whose `.o3d` is not in `model\`. |
| Scenery `[matl]` textures | 5,274 of 29,961 (17.6 %) | No file under the three tested folders. The `.dds` fallback was not applied in this count, so some of these may resolve at runtime. |
| Spline profiles (`[spline]`) | 4,182 of 119,370 (3.5 %) | Profiles missing in the install. |

**Which base wins.** For vehicles, the bus folder and the vehicle folder resolve almost the same set, so the data does not separate them. For scenery, the `model\` sub-folder and the object folder differ sharply for meshes (91.8 % against 0.1 %). For textures, the object's `texture\` folder covers most names; the global `Texture\` folder covers only 169 names.

---

## Code versus spec mismatches

| # | Topic | Spec says | Install and code | Impact |
| :--- | :--- | :--- | :--- | :--- |
| 1 | `[mesh]` base in `model.cfg` | `model.cfg`'s `[mesh]` paths are relative to the vehicle's `model\` folder, not to the config's folder ([model_cfg](../../src/formats/text/vehicles/model_cfg.md), `[mesh]` row). | The install resolves 97.4 % of meshes from the config's own folder and 4.3 % from `model\`. `crates/opts-mesh-dir/src/lib.rs` already defaults to the config's folder, tries `model\` when it resolves more meshes, and says the spec is out of date. **The code is ahead of the spec.** | Fix the spec. The code's rule matches the data. |
| 2 | Texture extension fallback | Only a missing `.bmp` falls back to a `.dds` of the same base name. Other extensions are not part of OMSI's chain ([textures](../../src/formats/textures.md), T204). | `crates/opts-bevy/src/model/texture_load.rs` (`find_texture`) tries the exact name, then `dds`, `bmp`, `tga`, `png` and `jpg` in each folder. It then falls back to a same-named file anywhere under the install (`find_by_name`). `crates/opts-world-load/src/road_surf_load.rs` and `crates/opts-catalogue/src/extract/refs.rs` (`texture_candidates`) use the same broad list. | **Code is more lenient than OMSI.** A texture OMSI would report as missing can render in OPTS. Either restrict the chain to the spec rule or record the broader rule as a deliberate deviation. |
| 3 | Sound name lookup | `wav.md` lists three bases: the cfg folder, its `Sound\` sub-folder, the vehicle's `Sound\`, and `..\` for shared sounds. | `crates/opts-world-load/src/job/lookup/files.rs` (`find_sound_file`) tries the cfg folder, then `Sounds\` with the base name only. It never tries the vehicle's `Sound\` folder. The scan needed that folder for 3 references. | Small. Those 3 references are silent misses in OPTS. |
| 4 | Counted lists (`[script]`, `[varnamelist]`, …) | OMSI crashes on a count mismatch. OPTS should log `WARN`, use the shorter list, and go on ([bus](../../src/formats/text/vehicles/bus.md), error section). | `crates/opts-omsi-vehicles/src/formats/vehicles/bus/blocks.rs` (`extract_counted_list`) takes at most the declared count and does not log. The caller was not checked for a warning. | Code uses the shorter list (matches). The warning is unverified. |
| 5 | Map tile availability | Q-G04 in [global-cfg](../../src/formats/map/global-cfg.md): 11,471 of 16,639 listed tiles exist. | This scan: 14,459 of 16,523 across the 47 map folders. The spec count may come from an earlier install or a different scope. | Spec numbers need a re-count before anyone relies on them. |
| 6 | `[couple_front]` | Listed in the `.bus` keyword table. | No occurrences in the install. | Code cannot be checked against data. |
| 7 | Scenery `[mesh]` base | `sco.md`'s `[mesh]` row gives no base rule. | Install: `model\` sub-folder. `crates/opts-catalogue/src/extract/refs.rs` (`scenery_refs`) tries `model\` first, then the object folder, which matches. | Spec gap, not a code error. Add the rule to `sco.md`. |
| 8 | Stray apostrophe in `[script]` | Not documented. | Two entries begin with `'`. | Data quirk. Decide whether OPTS strips it. |

---

## Worked chains

Each chain lists the hop, the key and the observed resolution rate. "Verified" means counted in this scan. "Spec" means taken from the spec and not counted.

### Chain A: a map's traffic

```
global.cfg          [map] tiles, [moneysystem], [groundtex]      verified (87.5 % tiles present)
  -> map folder     ailists.cfg (fixed name; chrono may swap it)  verified (151 files)
       -> .bus/.ovh/.zug lines, root-relative, tab weight        verified (1,600 / 1,679 = 95.3 %)
            -> .bus [model] -> model.cfg, bus folder             verified (1,488 / 1,493)
                 -> [mesh] -> .o3d, cfg folder (spec: model\)     verified, mismatch (97.4 % cfg folder)
                 -> [matl_*] textures, vehicle Texture\ folder    verified (90-97 % except bump maps 37 %)
            -> .bus [sound] -> sound cfg -> .wav, cfg folder      verified (97.7 % and 98.8 %)
            -> .bus [script], [varnamelist], [constfile]         verified (99.9 % or more)
  -> map folder     parklist_p.txt, humans.txt, drivers.txt       verified (100 %)
```

Not verified here: `unsched_vehgroups.txt` and `unsched_trafficdens.txt` (the groups they name), the depot `.hof` line, and the chrono overrides in `map/chrono.md`.

### Chain B: a scenery object placed on a tile

```
tile .map  [object] field 1 -> .sco, root-relative        verified (99.98 %)
  .sco     [mesh] -> .o3d, model\ sub-folder              verified (91.8 %)
           [collision_mesh] -> .o3d, model\ sub-folder    verified (91.9 %)
           [matl] name -> texture
               object texture\, then pack texture\, then Texture\   verified (82.4 %; Texture\ only 169)
               name not found -> .dds fallback for .bmp only   spec (T204), not re-tested
           [script] -> .osc in object folder              verified (99.6 %)
           [sound] -> sound cfg, object folder            verified (95.7 %)
```

Tile `[spline]` entries follow the same root-relative rule into `.sli` profiles (96.5 %, verified).

### Chain C: a vehicle's own presentation and sound

```
.bus [model] -> model.cfg (bus folder)                          verified (99.7 %)
  model.cfg [mesh] -> .o3d (cfg folder in practice)             verified, spec says model\ (mismatch)
  model.cfg [matl_envmap|lightmap|nightmap] -> vehicle Texture\  verified (89-97 %)
.bus [sound] -> sound cfg (bus folder) -> [sound]/[loopsound] -> .wav in cfg folder
                                                                verified (98.8 %; 3 need vehicle Sound\)
.bus [paths] and [passengercabin]                              verified (99.6 %)
```

---

## Mermaid overview

```mermaid
graph LR
  G[global.cfg] -->|map| T[tile .map]
  G -->|moneysystem| M[money .cfg]
  G -->|ticketpack| OTP[.otp]
  G -->|groundtex| TX[texture]
  MF[map folder] -->|fixed name| AL[ailists.cfg]
  AL -->|vehicle line| BUS[.bus]
  AL -->|vehicle line| OVH[.ovh / .zug]
  MF -->|list| SCO0[.sco]
  MF -->|list| HUM[.hum]
  T -->|object| SCO[.sco]
  T -->|spline| SLI[.sli]
  SLI -->|profile| TX
  SCO -->|mesh| O3D[.o3d]
  SCO -->|matl| TX
  SCO -->|script| OSC[.osc]
  SCO -->|sound| SC[sound .cfg]
  BUS -->|model| MC[model.cfg]
  BUS -->|sound| SC
  BUS -->|script| OSC
  BUS -->|varnamelist| VL[variable list]
  BUS -->|constfile| CF[constant file]
  BUS -->|paths / passengercabin| PC[paths / cabin .cfg]
  BUS -->|number| ORG[.org]
  BUS -->|couple_back| BUS
  MC -->|mesh| O3D
  MC -->|matl_*| TX
  SC -->|wav| WAV[.wav]
```

---

## Open questions

| ID | Question | Priority |
| :--- | :--- | :--- |
| Q-R01 | Does OMSI resolve `[mesh]` against the config's folder or the `model\` folder? The install says the config's folder for 97 % of meshes. A mutation test (move one `.o3d`) settles it. | 🔴 High |
| Q-R02 | Why do 63 % of `[matl_bumpmap]` names point at absent files? Is OMSI silently skipping them, or are they resolved by a rule not yet in the spec? | 🔴 High |
| Q-R03 | Which texture fallbacks does OMSI really run at load time? The spec says only `.bmp` to `.dds`; the code tries five extensions and a global name search. Needs a test with a missing `.tga` and a present `.dds`. | 🟡 Medium |
| Q-R04 | Does the vehicle's `Sound\` folder ever act as a base for `[sound]` names in OMSI, or are those 3 references errors? | 🟢 Low |
| Q-R05 | Spec Q-G04 (11,471 of 16,639 tiles) does not match this scan (14,459 of 16,523). Which scope did the spec use? Answered in part 2026-11-29 ([report 01, Re-count](01-installation-inventory.md#re-count-2026-11-29-iss-105-iss-107)): this scan's scope is the 47 root `global.cfg` `[map]` records (16,523) and reproduces exactly; no scope tested gives 16,639 or 11,471 on this install. Open: the spec's earlier figure. |
| Q-R06 | Do the 79 stale `ailists.cfg` vehicle lines cause OMSI to skip the entry, or to fail the group? | 🟡 Medium |
| Q-R07 | Is `[couple_front]` used by any vehicle outside this install? | 🟢 Low |
| Q-R08 | Does OMSI accept the leading apostrophe in two `[script]` lines? | 🟢 Low |
| Q-R09 | What is the `.dds` fallback for scenery textures in practice? The 5,274 dangling `[matl]` names may resolve at runtime. | 🟡 Medium |

---

## Terms this report introduces

- **Reference relation** — one place where a file names another file, with the key or section that makes it and the base it is relative to.
- **Path base** — the folder a reference is relative to: root, bus folder, cfg folder, object folder or pack.
- **Dangling reference** — a reference whose target does not exist under the tested base.
- **Counted list** — a key followed by a count line and that many path lines (`[script]`, `[varnamelist]`, `[constfile]`).
- **Fixed-name companion** — a file the engine finds by a fixed name in a folder (for example `ailists.cfg`), not by a key.
- **Resolution rate** — resolved references divided by all references of one relation, counted per reference line.
- **Config folder rule** — the convention that `[mesh]` names are relative to the folder of the config that holds them, the rule the install follows.
- **Extension fallback** — trying another image extension for a missing texture name. OMSI uses only `.bmp` to `.dds`.
