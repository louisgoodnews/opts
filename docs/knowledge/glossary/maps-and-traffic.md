# Glossary: Maps and traffic

| Metadata | Value |
| :--- | :--- |
| **Scope** | Map folders and their files (tiles, terrain, water, light maps, `global.cfg`, saved situations, list and calendar files, chrono overlays); placed map content (`.sco`, `.sli`); AI road traffic; scheduled traffic; timetables and transit terms |
| **Date** | 2026-12-14 |
| **Status** | 🟡 Draft for owner review. One of four domain glossaries (see [hub README](../README.md)) |
| **Code state** | Checked at commit `b77ad4d7` |
| **Evidence base** | [Report 01](../reports/01-installation-inventory.md) (census, 2026-11-27), [Report 02](../reports/02-format-coverage.md) (coverage, 2026-10-04 inventory), [Report 03](../reports/03-terminology-audit.md) (terms, 2026-11-27), [Report 04](../reports/04-reference-graph.md) (references, 2026-11-27) |

[Back to the hub](../README.md). Rules: [strategy](../strategy.md).

## How to read the tags

| Tag | Meaning in this file |
| :---: | :--- |
| **[C]** | Counted over the whole install or repository. The date given is the scan date. Spec counts carry the date of their page. |
| **[S]** | Statistics over a sample. |
| **[H]** | Seen in individual files. Names only, never content. |
| **[K]** | A fact about what OPTS code does, as `crates/<crate>/path.rs:line` at commit `b77ad4d7`. Checked on 2026-12-14 by grep or read. |
| **[M]** | A Mutation Kit result. None is accepted in this file: the spec pages that cite Mutation Kit 2 give no test ID, so those claims are marked ❓ (ISS-098). |
| 📚 | Community wiki fact, restated in our own words. Source named in the [community cross-check](../../src/formats/community-crosscheck.md). |
| 🌐 | Public literature. Title and URL are given in the entry. |
| ❓ | Unverified or a hypothesis. The Q-ID that would settle it is named. |

Counts are never mixed across reports without a note. Report 01 counts files on disk. Report 04 counts references per line. Spec counts are from the date of their page.

## Index

| Term | Kind | Status |
| :--- | :--- | :---: |
| [Agent (simulation)](#agent-simulation) | OPTS concept | 🟡 |
| [AI group](#ai-group) | OMSI concept | 🟡 |
| [AI vehicle](#ai-vehicle) | OMSI concept | 🟡 |
| [Ailist](#ailist) | File, `ailists.cfg` | 🟢 |
| [Busstop](#busstop) | OMSI concept | 🟡 |
| [Chrono](#chrono) | OMSI concept (homonym) | 🟡 |
| [Conflict zone](#conflict-zone) | OPTS concept | 🟡 |
| [Consist](#consist) | OMSI concept | 🟡 |
| [Course](#course) | OMSI term | 🔴 |
| [Deadheading](#deadheading) | Transit term | ⚪ |
| [Depot](#depot) | OMSI concept (homonym) | 🟡 |
| [Despawn and spawn disc](#despawn-and-spawn-disc) | OPTS concept | 🟡 |
| [Dwell time](#dwell-time) | Transit term | 🟡 |
| [Dynamic model](#dynamic-model) | OPTS concept | 🟡 |
| [GTFS](#gtfs) | External standard | ⚪ |
| [Headway](#headway) | Transit term (homonym) | ⚪ |
| [Hof](#hof) | File, `.hof` | 🟡 |
| [Holidays](#holidays) | File, `Holidays.txt` | 🟡 |
| [IBIS](#ibis) | Abbreviation | 🟡 |
| [IDM](#idm) | OPTS concept | 🟡 |
| [Kinematic model](#kinematic-model) | OPTS concept (homonym) | 🟡 |
| [Lane](#lane) | OPTS concept | 🟡 |
| [Light map](#light-map) | File, `.map.LM.bmp` | ⚪ |
| [Line](#line) | OMSI term | 🟡 |
| [Map](#map) | OMSI concept | 🟡 |
| [Map manifest](#map-manifest) | File, `global.cfg` | 🟡 |
| [Path](#path) | OMSI term | 🟡 |
| [Population lists](#population-lists) | File group | 🟡 |
| [Profile](#profile) | OMSI term | 🟡 |
| [Prt](#prt) | File, `.map.prt` | 🔴 |
| [RAPTOR](#raptor) | Algorithm | ⚪ |
| [Route](#route) | Homonym | 🟡 |
| [Run](#run) | Transit term | 🟡 |
| [Saved situation](#saved-situation) | File, `.osn` | 🟡 |
| [Scenery object](#scenery-object) | File, `.sco` | 🟢 |
| [Scheduled traffic](#scheduled-traffic) | OPTS concept | 🟡 |
| [Signal route](#signal-route) | File, `signalroutes.cfg` | ⚪ |
| [Spline](#spline) | Editor term | 🟡 |
| [Stop](#stop) | Transit term (homonym) | 🟡 |
| [Terrain](#terrain) | File, `.map.terrain` | 🟡 |
| [Tile](#tile) | File, `tile_<x>_<y>.map` | 🟡 |
| [Time factor](#time-factor) | OPTS concept | 🟡 |
| [Timetable](#timetable) | Transit term | 🟡 |
| [TTData](#ttdata) | Folder and file set | 🟡 |
| [Tour](#tour) | Transit term | 🟡 |
| [Traffic density](#traffic-density) | OMSI concept | 🟡 |
| [Traffic light program](#traffic-light-program) | OMSI concept | 🟡 |
| [Traffic rule](#traffic-rule) | OMSI concept | 🟡 |
| [Trip](#trip) | Transit term (homonym) | 🟡 |
| [Unscheduled traffic](#unscheduled-traffic) | OMSI concept | 🟡 |
| [Water](#water) | File, `.map.water` | 🟡 |

---

### Agent (simulation)

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept |
| **Domain** | Maps and traffic |
| **Definition** | An AI road user of the traffic model: one vehicle on one lane, with a position, a speed and a driver law. |
| **Spec** | - (design page: [AI road traffic](../../src/architecture/ai-traffic.md)) |
| **Report** | [03 §4](../reports/03-terminology-audit.md) (term "Agent"; homonym 7) |
| **Code home** | `crates/opts-traffic/src/agent.rs:66` (`Agent`), `crates/opts-traffic/src/agent/world.rs:14` (`TrafficWorld`) (checked by grep, 2026-12-14) |
| **Evidence** | [K] |
| **Status** | 🟡 Draft. Kinematic motion and scheduled routes exist in code; calibration is open |
| **Open** | Q-AI01, Q-AI04 |
| **Aliases** | `Agent`; "AI road user" in the design page |
| **Not to be confused with** | A coding or AI-session agent. The hub never uses bare "agent" for one. An [AI vehicle](#ai-vehicle) is the OMSI vehicle that an agent moves. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Lane](#lane), [IDM](#idm), [Scheduled traffic](#scheduled-traffic) |

Notes:

- `Agent` holds `lane` (a `LaneId`), `s` (front bumper position, metres along the lane), `speed` (m/s), `params` (`IdmParams`), `plan` (the lanes after the current one, about 150 m ahead) and, for scheduled vehicles, `route` and `stops` [K] `crates/opts-traffic/src/agent.rs:66` (fields `route` at line 83, `stops` at line 85).
- The design page describes `route` as a later extension that needs a new field ([AI road traffic §8](../../src/architecture/ai-traffic.md)). The field exists in code. The design page is stale on this point [K].
- Calibration against OMSI's own AI speeds and headways has not been measured. Any number for an agent's behaviour is ❓ (Q-AI01, Q-AI04).

---

### AI group

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI concept (file block) |
| **Domain** | Maps and traffic |
| **Definition** | A named set of AI vehicles with relative spawn weights, written as one `[aigroup_2]` block in `ailists.cfg`. |
| **Spec** | [Map Lists & Calendars](../../src/formats/map/lists.md) |
| **Report** | [01 extension table](../reports/01-installation-inventory.md) (151 `ailists.cfg` files, 2026-11-27); [04 Reference relations](../reports/04-reference-graph.md) (`ailists.cfg` to vehicle, 1,600 of 1,679 resolved) |
| **Code home** | `crates/opts-omsi-map/src/formats/map/lists.rs:20` (`AiLists`); group type in `crates/opts-omsi-ailist/src/lib.rs:26` (`AiGroup`) [K] |
| **Evidence** | [C] (lists spec, 2026-10-04); [K] |
| **Status** | 🟡 Draft. Parsed; the weight default is open |
| **Open** | Q-L03, Q-AI03 |
| **Aliases** | `[aigroup_2]`; depot groups use `[aigroup_depot]` |
| **Not to be confused with** | [Depot](#depot) groups, which hold fleet rows, and [Traffic density](#traffic-density) groups, which are named in `unsched_vehgroups.txt` |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Ailist](#ailist), [Unscheduled traffic](#unscheduled-traffic) |

Notes:

- The group name is on the line after `[aigroup_2]`. Each entry line holds a vehicle file, a tab and an optional weight [H] (lists spec).
- 760 of 2,187 entries in the installed corpus have no weight (2026-10-11, test `ai_lists_corpus`, [C] as quoted by the [AI road traffic](../../src/architecture/ai-traffic.md) page). OPTS counts a missing weight as `1` in `AiGroup::total_weight` (`crates/opts-omsi-ailist/src/lib.rs:36`) [K]; whether OMSI does the same is ❓ (Q-AI03).
- Five list files have no `NormalCars` group [C] (same source). The group name `NormalCars` is required by no code path that this entry has checked. ❓

---

### AI vehicle

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI concept |
| **Domain** | Maps and traffic |
| **Definition** | A vehicle file (`.bus` or `.ovh`) that the map's AI lists can spawn without a driver. |
| **Spec** | [Map Lists & Calendars](../../src/formats/map/lists.md); [AI vehicle config](../../src/architecture/ai-vehicle-config.md) |
| **Report** | [03 §4](../reports/03-terminology-audit.md) (term "Agent") |
| **Code home** | `crates/opts-traffic/src/agent.rs:66` holds the traffic state [K]. The vehicle profile built from the vehicle files is `AiProfile` at `crates/opts-omsi-vehicles/src/formats/vehicles/ai_profile.rs:55` [K] |
| **Evidence** | [K]; spec claims [C] or ❓ as marked in the spec |
| **Status** | 🟡 Draft |
| **Open** | Q-AI02 (resolved in the design page for `[ai_veh_type]`); Q-AI04 |
| **Aliases** | AI car, AI bus, AI truck (informal) |
| **Not to be confused with** | [Agent (simulation)](#agent-simulation), which is the traffic model's state for one such vehicle |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Ailist](#ailist), [AI group](#ai-group) |

Notes:

- `[ai_veh_type]` values are `0` passenger car, `1` cab, `2` bus, `3` truck, from the vehicle files [C] (AI road traffic §2 and the open-question table, Q-AI02). The code legend is at `crates/opts-omsi-vehicles/src/formats/vehicles/bus/extras.rs:30` [K].
- The AI driver in OMSI sets only the pedal and indicator variables; the vehicle's own script turns them into force [C] (AI road traffic §2.2, which quotes the shared AI script; read-only, not copied).

---

### Ailist

| Field | Value |
| :--- | :--- |
| **Kind** | File, `ailists.cfg` (fixed name in a map folder) |
| **Domain** | Maps and traffic |
| **Definition** | The map's list of AI groups and their vehicles, read by name from the map folder. |
| **Spec** | [Map Lists & Calendars](../../src/formats/map/lists.md) |
| **Report** | [01](../reports/01-installation-inventory.md) (151 files, 2026-11-27); [04 Chain A](../reports/04-reference-graph.md) (fixed-name companion) |
| **Code home** | `crates/opts-omsi-map/src/formats/map/lists.rs:20` (`AiLists`); legacy syntax in `crates/opts-omsi-ailist/src/lib.rs` [K] |
| **Evidence** | [C] (151 files, 2026-11-27, report 01; 04 resolution 1,600 of 1,679, 2026-11-27); [K] |
| **Status** | 🟢 Specified (lists spec). The lists spec now names the parser as `opts_omsi_map::formats::map::lists` (ISS-103, 2026-11-29) |
| **Open** | Q-L02 (variant selection), Q-R06 (stale lines) |
| **Aliases** | `ailists.cfg`; `ailists_#low.cfg`, `ailists_#upd.cfg` (variants) |
| **Not to be confused with** | [AI group](#ai-group) (one block inside the file) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Chrono](#chrono), [Traffic density](#traffic-density) |

Notes:

- 79 of 1,679 vehicle lines (4.7 %) name a `.bus` or `.ovh` that is missing although its folder exists [C] (04, 2026-11-27). Whether OMSI skips the entry or fails the group is ❓ (Q-R06).
- A chrono entry can replace groups with `ailists_#upd.cfg` [C] (chrono spec, 2026-10-17).

---

### Busstop

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI concept (the word is used for two things) |
| **Domain** | Maps and traffic |
| **Definition** | A bus stop as a scenery object on the map and, separately, as a stop record in `Busstops.cfg` that a trip refers to by number. |
| **Spec** | [Timetable files](../../src/formats/map/timetables.md) (`Busstops.cfg`); [Scenery object](../../src/formats/text/sco.md) (bus stop as a category) |
| **Report** | [03 Terms](../reports/03-terminology-audit.md) (row "Busstop", 50 / 50 uses) |
| **Code home** | `crates/opts-omsi-timetable/src/busstops.rs:25` (`parse_busstops`) [K]; scheduled stop points in `crates/opts-traffic/src/agent/stops.rs` [K] |
| **Evidence** | [C] (timetable spec, 2026-10-04: 5,528 `[busstop]` records over 62 files); [K] |
| **Status** | 🟡 Draft |
| **Open** | Q-TT-06 (how OMSI detects a bus at a stop); Q-T08 (how the ID code resolves to the stop object) |
| **Aliases** | Stop record (`[busstop]` in `Busstops.cfg`); station (`[station_typ2]`) |
| **Not to be confused with** | [Stop](#stop) (the transit sense); the `[busstop]` keyword is not a key of `.sco` files |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [TTData](#ttdata), [Stop](#stop) |

Notes:

- `Busstops.cfg` line 3 is the station ID. The `[station_typ2]` lines of trips name the same IDs, and every such ID in the corpus names a stop in its map's list [C] (timetable text spec, 2026-10-19).
- The scenery format page lists bus stops as an object category [C] (`sco` spec). It has no `[busstop]` keyword. Report 03 says it does; this entry follows the spec text (see the disagreement list at the end of this file).

---

### Chrono

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI concept (dated overlay) |
| **Domain** | Maps and traffic |
| **Definition** | A dated set of changes in a `Chrono/<entry>` folder that replaces a map's timetables, tiles, AI lists or density while its date range is active. |
| **Spec** | [Chrono overlays](../../src/formats/map/chrono.md) |
| **Report** | [01 extension table](../reports/01-installation-inventory.md) (`.chronoterrrelevant` 18 files, 2026-11-27); [03 Terms](../reports/03-terminology-audit.md) (row "Chrono", homonym 8) |
| **Code home** | `crates/opts-omsi-map/src/formats/chrono/` (`entry.rs`, `data.rs`) [K] |
| **Evidence** | [C] (455 chrono folders, 2026-10-04); [C] (corpus of 494 entries, 2026-10-17, per spec); [K] |
| **Status** | 🟢 Implemented in code (spec); OMSI behaviour not tested in-engine (❓) |
| **Open** | Q-CH01 (in-engine check of `.chronoterrrelevant`) |
| **Aliases** | `Chrono`, chrono entry, chronology (wiki term 📚) |
| **Not to be confused with** | The Rust `chrono` crate (time stamps, `Cargo.toml`); the word is used for both in code. Also [Light map](#light-map) is not chrono-related. |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Tile](#tile), [TTData](#ttdata), [Ailist](#ailist), [Traffic density](#traffic-density) |

Notes:

- Active when the start date is on or before the session date and the end date, if any, is on or after it [C] (chrono spec, 494-entry corpus, 2026-10-17).
- Overlay tiles are diffs of the base tile. Terrain and water files never change in an entry [C] (same source).
- Order of application is by start date, then folder path; later entries apply over earlier ones [C] (same source; Q-CH03 resolved in the spec).
- `timeline.prt.cfg` is a generated cache of chrono paths, not the source of truth [C] (same source).

---

### Conflict zone

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept |
| **Domain** | Maps and traffic |
| **Definition** | A stretch where two traffic flows cross or merge, which the agents take in turn. |
| **Spec** | [AI road traffic](../../src/architecture/ai-traffic.md) (section 4 and section 6) |
| **Report** | - |
| **Code home** | `crates/opts-traffic-lanes/src/conflict.rs:86` (`LaneGraph::conflicts`) [K] |
| **Evidence** | [K]; the design page's thresholds (1.6 m, 20° to 160°) match the constants at `crates/opts-traffic-lanes/src/conflict.rs:23-27` [K] |
| **Status** | 🟡 Draft |
| **Open** | Q-AI07 (unconnected lane ends), Q-AI11 |
| **Aliases** | - |
| **Not to be confused with** | OMSI's junction objects, which hold every movement as paths ([AI road traffic §4](../../src/architecture/ai-traffic.md)) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Lane](#lane), [Traffic light program](#traffic-light-program) |

Notes:

- The code finds crossing and merging lanes geometrically, not from OMSI data [K] (`crates/opts-traffic-lanes/src/conflict.rs:86`). The design page gives the thresholds (within 1.6 m, 20 to 160 degrees). The code constants `RADIUS`, `MIN_ANGLE` and `MAX_ANGLE` at `crates/opts-traffic-lanes/src/conflict.rs:23-27` [K] match them. The design page names the module `opts_traffic::conflict`; the code is in `opts-traffic-lanes`. Whether those values suit OMSI is ❓.
- Whether OMSI's AI takes turns this way is not known ❓ (Q-AI11).

---

### Consist

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI concept (also used by the vehicles domain; the vehicles writer owns the bus-side entry) |
| **Domain** | Maps and traffic |
| **Definition** | The whole formation a player or an AI drives, as its vehicle segments in order, with the coupling between them. |
| **Spec** | [Rail and train files](../../src/formats/text/zug.md) (`.zug`); [articulation](../../src/architecture/articulation.md) |
| **Report** | [01 extension table](../reports/01-installation-inventory.md) (246 `.zug` in `Trains/`, 2026-11-27); [03 Terms](../reports/03-terminology-audit.md) (row "Consist") |
| **Code home** | `crates/opts-consist-plan` (crate description: "Where every file of a consist goes") [K]; `crates/opts-omsi-scenery/src/formats/trains/zug.rs` reads `.zug` [K] |
| **Evidence** | [C] (count, 2026-11-27); [K] |
| **Status** | 🟡 Draft |
| **Open** | - |
| **Aliases** | `.zug` file (the file that holds a formation) |
| **Not to be confused with** | [Trip](#trip) and [Run](#run), which are timetable items |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Scenery object](#scenery-object) |

Notes:

- The `.zug` spec page was checked for its parser section (`Parser behaviour`, which names `crates/opts-omsi-scenery/src/formats/trains/zug.rs`). The articulation page was not read. Field-level claims are ❓.

---

### Course

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI term (the strategy lists it as an OMSI transit term) |
| **Domain** | Maps and traffic |
| **Definition** | A numbered variant of a line that the IBIS display selects. Not defined in the spec. |
| **Spec** | - (the [hof page](../../src/formats/text/vehicles/hof.md) describes route codes, not courses) |
| **Report** | [03 Terms](../reports/03-terminology-audit.md) (row "Course"; route code "line × 100 + course") |
| **Code home** | `crates/opts-omsi-vehicles/src/formats/vehicles/hof.rs:73` (`HofRoute`) takes the number as a route code; its doc comment at line 74 reads "e.g. `13001` for Line 130 Route 01" [K] |
| **Evidence** | [K]; the 03 reading ("course") is ❓ |
| **Status** | 🔴 Not specified. Named in report 03 and in the code's route description; the spec does not define it |
| **Open** | Q-HOF-002 is closed and does not cover this. A new question is needed: is the second part of a route code a course, a route number, or both? |
| **Aliases** | Route number (code comment) |
| **Not to be confused with** | [Route](#route) (lane sequence in OPTS) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Line](#line), [IBIS](#ibis), [Hof](#hof) |

---

### Deadheading

| Field | Value |
| :--- | :--- |
| **Kind** | Transit term |
| **Domain** | Maps and traffic |
| **Definition** | Running a vehicle without passengers, for example to or from a depot. |
| **Spec** | - |
| **Report** | [03 §4](../reports/03-terminology-audit.md) (row "Deadheading": doc hits 1, crate hits 0) |
| **Code home** | - (no match in `crates/**/*.rs`, checked 2026-11-27) |
| **Evidence** | [K] (absence, grep 2026-11-27) |
| **Status** | ⚪ Not used in code. The only other use is the legacy glossary |
| **Open** | - |
| **Aliases** | Empty running |
| **Not to be confused with** | Depot runs in `.ttl` files, which the timetable spec names as "depot run" such as `BF_HOFS-UASP` [C] (timetable text spec) |
| **Verified** | 2026-12-14, code, glossary editor |
| **Related** | [Depot](#depot), [Tour](#tour) |

---

### Depot

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI concept (homonym) |
| **Domain** | Maps and traffic |
| **Definition** | The place where a vehicle group is kept. In OMSI files the word also names the `.hof` data file of a bus and the group rows of `ailists.cfg`. |
| **Spec** | [Hof](../../src/formats/text/vehicles/hof.md); [Map Lists & Calendars](../../src/formats/map/lists.md) (depot groups) |
| **Report** | [03 Terms](../reports/03-terminology-audit.md) (row "Depot", homonym 9) |
| **Code home** | `crates/opts-omsi-map/src/formats/map/lists/depot.rs:33` (`DepotGroup`) [K]; `crates/opts-bevy/src/route/depot.rs` (discovery of `.hof` and `TTData` files) [K] |
| **Evidence** | [C] (lists spec, 2026-10-04, 821 of 1,136 depot occurrences name an installed `.hof`); [K] |
| **Status** | 🟡 Draft |
| **Open** | Q-I05 (whether the game reads `.hof` folders moved by local scripts) |
| **Aliases** | Standard depot (`[standarddepot]` in `global.cfg`); depot group (`[aigroup_depot]`) |
| **Not to be confused with** | [Hof](#hof) (the file). The file is German for depot or yard; the depot is the place |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Ailist](#ailist), [Hof](#hof), [Deadheading](#deadheading) |

---

### Despawn and spawn disc

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept |
| **Domain** | Maps and traffic |
| **Definition** | The ring around the camera where AI vehicles appear, and the radius beyond which they are removed. |
| **Spec** | [AI road traffic §5](../../src/architecture/ai-traffic.md) |
| **Report** | - |
| **Code home** | `crates/opts-world-load/src/traffic.rs:48` (`SPAWN_MIN_M` 80.0), `:50` (`SPAWN_MAX_M` 220.0), `:52` (`DESPAWN_M` 320.0); `crates/opts-world-load/src/traffic/motion.rs:15` (`SCHEDULED_DESPAWN_M` 700.0), `:20` (`RETIRE_FAR_M` 80.0) [K] |
| **Evidence** | [K] |
| **Status** | 🟡 Draft. The radii are OPTS choices, not OMSI values |
| **Open** | Q-AI04 (OMSI's spawn and despawn radii) |
| **Aliases** | Traffic disc |
| **Not to be confused with** | Pedestrian spawn range (`SPAWN_MIN_M` 25.0, `SPAWN_MAX_M` 140.0 in `crates/opts-world-load/src/pedestrians.rs:39,41`) [K] |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Lane](#lane), [Scheduled traffic](#scheduled-traffic), [Time factor](#time-factor) |

Notes:

- A vehicle that is in a scheduled run is removed 8 s after it arrives at the last stop, if it is at least 80 m from the camera [K] (`crates/opts-world-load/src/traffic/motion.rs:17` (`RETIRE_AFTER_S` 8.0), `:20` (`RETIRE_FAR_M`)).
- The design page's density target uses a 320 m disc around the camera (`ai-traffic.md` §5, line 178) [C]. The code's despawn radius is 320 m [K] (`crates/opts-world-load/src/traffic.rs:52`).

---

### Dwell time

| Field | Value |
| :--- | :--- |
| **Kind** | Transit term |
| **Domain** | Maps and traffic |
| **Definition** | The time a vehicle stands at a stop before it may leave. |
| **Spec** | [Timetable (text)](../../src/formats/text/timetable.md) (`Busstops.cfg` line 4); [GTFS notes](../../src/formats/map/gtfs.md) |
| **Report** | - |
| **Code home** | `crates/opts-traffic/src/agent/stops.rs:34` (`StopPoint::min_dwell_s`, the shortest time after arrival) [K] |
| **Evidence** | [C] (value distribution, 2026-10-19, spec); ❓ for the unit and meaning |
| **Status** | 🟡 Draft. The OMSI source of the value is not confirmed |
| **Open** | Q-TT-02 (`[profile_otherstopping]` and `Busstops.cfg` line 4 as seconds), GTFS-Q04 |
| **Aliases** | Standing time (`Busstops.cfg`) |
| **Not to be confused with** | [Headway](#headway) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Stop](#stop), [Timetable](#timetable) |

Notes:

- The `Busstops.cfg` line 4 values are 0 for 22 %, 5 for 17 %, 10 for 7 % of 5,506 stops [C] (timetable text spec, 2026-10-19). Their unit is ❓ (Q-TT-02).

---

### Dynamic model

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept |
| **Domain** | Maps and traffic |
| **Definition** | The planned mode in which an AI vehicle runs its own script and physics, driven by the traffic model's pedal requests. |
| **Spec** | [AI vehicle config](../../src/architecture/ai-vehicle-config.md) (states the dynamic mode is open); [AI road traffic §5](../../src/architecture/ai-traffic.md) (design) |
| **Report** | [03 §4](../reports/03-terminology-audit.md) (row "Kinematic mode / dynamic mode": "not built") |
| **Code home** | Traffic runs in kinematic mode: `crates/opts-world-load/src/traffic.rs:1` [K]. Scheduled vehicles run their scripts but the traffic engine still moves them: `crates/opts-world-load/src/traffic/ai_script.rs:1-11` [K]. The scripted-drive helper `crates/opts-scripted-drive` is used by `crates/opts-world-load/src/traffic/ai_script/fallback.rs:8` [K] |
| **Evidence** | [K]; the state of the helper in play is ❓ |
| **Status** | 🟡 Draft. Not the traffic model's driving mode today; the helper's role is ❓ |
| **Open** | Q-AI01 (speeds that a dynamic vehicle would need to match) |
| **Aliases** | Script-driven mode |
| **Not to be confused with** | [Kinematic model](#kinematic-model) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Agent (simulation)](#agent-simulation), [IDM](#idm) |

---

### GTFS

| Field | Value |
| :--- | :--- |
| **Kind** | External standard (future target) |
| **Domain** | Maps and traffic |
| **Definition** | The General Transit Feed Specification, a folder of text tables for scheduled public transport. OPTS does not read or write it. |
| **Spec** | [GTFS compatibility notes](../../src/formats/map/gtfs.md) (a future target) |
| **Report** | [03 Terms](../reports/03-terminology-audit.md) (row "GTFS": "future target") |
| **Code home** | - (no GTFS reader or writer; the page says none exists) [K] (grep 2026-11-27, no matches for `gtfs` in `crates/`) |
| **Evidence** | [K] (absence); 🌐 GTFS field names are from the public standard as the spec authors knew it, not checked against the current reference (per the spec) |
| **Status** | ⚪ Not used in code. Future target, tracked by [M-0004](../../src/roadmap/phase-1/M-0004.md) (low priority, "Long-term integration target") |
| **Open** | GTFS-Q01 to GTFS-Q05 (see the GTFS page) |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Timetable](#timetable), [TTData](#ttdata) |

---

### Headway

| Field | Value |
| :--- | :--- |
| **Kind** | Transit term (homonym) |
| **Domain** | Maps and traffic |
| **Definition** | The time between two successive vehicles on one route, as a transit term. OMSI timetable files hold no headway key. |
| **Spec** | - |
| **Report** | [03 §5](../reports/03-terminology-audit.md) (row "Headway" in the strategy's homonym list) |
| **Code home** | - for the transit sense. The IDM parameter `time_headway` is a different term: `crates/opts-car-following/src/lib.rs:39` [K] |
| **Evidence** | [K] (absence of a transit headway; grep 2026-11-27) |
| **Status** | ⚪ Not used in code as a transit term |
| **Open** | - |
| **Aliases** | Time gap (IDM sense; code calls it the desired time headway `T`) |
| **Not to be confused with** | [IDM](#idm) parameter `T` (car-following gap in seconds), which is an AI driver setting, not a timetable value. Also [Dwell time](#dwell-time) |
| **Verified** | 2026-12-14, code, glossary editor |
| **Related** | [Timetable](#timetable) |

---

### Hof

| Field | Value |
| :--- | :--- |
| **Kind** | File, `.hof` (German for depot or yard) |
| **Domain** | Maps and traffic (the vehicles writer may also cite it) |
| **Definition** | A bus data file that holds the destinations, stop names, route codes and trip rows the bus displays use, separate from the vehicle model. |
| **Spec** | [Hof (`.hof`)](../../src/formats/text/vehicles/hof.md) |
| **Report** | [01 extension table](../reports/01-installation-inventory.md): 626 `.hof` files, 49.5 MiB (2026-11-27); [02 §coverage](../reports/02-format-coverage.md): 27,729 files (2026-10-04 inventory) |
| **Code home** | `crates/opts-omsi-vehicles/src/formats/vehicles/hof.rs:23` (`HofFile`), `:51` (`HofTerminus`), `:64` (`HofBusStop`), `:73` (`HofRoute`) [K] |
| **Evidence** | [C] (spec text, 2026-10-07); [K] |
| **Status** | 🟢 Specified (hof spec). The spec's own count is 27,779 files under `Vehicles/` (`hof_corpus` test, date not stated) |
| **Open** | Q-I05, Q-HOF-002 (closed), Q-HOF-001 (closed) |
| **Aliases** | `.hof`, `Hof`, "Depot (Hof)" as the spec's page title |
| **Not to be confused with** | [Depot](#depot) (the place); [Route](#route) (IBIS entries in the file) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [IBIS](#ibis), [Stop](#stop), [Busstop](#busstop) |

Notes:

- The count of `.hof` files is not settled: 626 in report 01 (2026-11-27), 27,729 in report 02 (2026-10-04 inventory), 27,779 in the hof spec. The first and the last differ in scope and method. This is an open count question, not in the ISS-107 list (see the disagreements list).
- The file has one block pair per route, for the IBIS system [C] (spec).

---

### Holidays

| Field | Value |
| :--- | :--- |
| **Kind** | File, `Holidays.txt` and `Holidays_<LANG>.txt` |
| **Domain** | Maps and traffic |
| **Definition** | A map's calendar of public holidays and school holiday periods, used to choose a day kind for the density schedules. |
| **Spec** | [Map Lists & Calendars](../../src/formats/map/lists.md) |
| **Report** | [01 extension table](../reports/01-installation-inventory.md) (not counted by name); lists spec: 81 files, 2026-10-04 [C] |
| **Code home** | `crates/opts-holidays/src/parse.rs:40` (`Holidays::parse`); struct at `crates/opts-holidays/src/calendar.rs:36` [K] |
| **Evidence** | [C] (lists spec, 2026-10-04); [K] |
| **Status** | 🟡 Draft. Parsed; the density use is partly ❓ |
| **Open** | Q-L04 (`[DST]` numbers), holiday use in density is ❓ (lists spec, `unsched_trafficdens`) |
| **Aliases** | `[holidays]` (school period), `[holiday]` (public holiday) |
| **Not to be confused with** | [Chrono](#chrono) (dated overlay, which is a different mechanism) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Traffic density](#traffic-density), [Time factor](#time-factor) |

---

### IBIS

| Field | Value |
| :--- | :--- |
| **Kind** | Abbreviation |
| **Domain** | Maps and traffic |
| **Definition** | The bus passenger display and driver terminal system whose route, destination and stop texts are kept in the `.hof` file. |
| **Spec** | [Hof](../../src/formats/text/vehicles/hof.md) (IBIS paragraph) |
| **Report** | [03 Terms](../reports/03-terminology-audit.md) (row "IBIS") |
| **Code home** | `crates/opts-omsi-vehicles/src/formats/vehicles/hof.rs:40` (the `[infosystem_*]` route definitions) [K] |
| **Evidence** | [C] (hof spec, 2026-10-07; keyword census); [K] |
| **Status** | 🟡 Draft. The expansion is not established |
| **Open** | IBIS expansion (strategy §8.2, not blocking): the expansion "Integrated Board Information System" is in the legacy glossary only, so it stays "not established" |
| **Aliases** | Info system (the `[infosystem_*]` keywords) |
| **Not to be confused with** | [Route](#route) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Hof](#hof), [Course](#course) |

---

### IDM

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept (the car-following law) |
| **Domain** | Maps and traffic |
| **Definition** | The Intelligent Driver Model: a car-following law that sets an AI vehicle's acceleration from its speed and the gap and speed difference to the vehicle ahead. |
| **Spec** | [AI road traffic §4](../../src/architecture/ai-traffic.md) |
| **Report** | [03 §4](../reports/03-terminology-audit.md) (row "IDM", 28 / 44 uses); moved here from engine and project by strategy §9.5 |
| **Code home** | `crates/opts-car-following/src/lib.rs:29` (`IdmParams`), `:147` (`acceleration`) [K] |
| **Evidence** | 🌐 M. Treiber, A. Hennecke, D. Helbing, "Congested traffic states in empirical observations and microscopic simulations", Phys. Rev. E 62 (2000); summary at [traffic-simulation.de](https://traffic-simulation.de/info/info_IDM.html). [K] for the code |
| **Status** | 🟡 Draft. The parameters are city defaults from the literature, not calibrated against OMSI ❓ |
| **Open** | Q-AI01 |
| **Aliases** | Intelligent driver model |
| **Not to be confused with** | [Headway](#headway) (the parameter `T` is the same idea; the transit sense is different) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Agent (simulation)](#agent-simulation), [Kinematic model](#kinematic-model) |

Notes:

- The formula is in the crate's own documentation [K] (`crates/opts-car-following/src/lib.rs`, header).
- The IDM is the AI car-following law. The MOBIL lane-change model is a separate module [C] (AI road traffic §4).

---

### Kinematic model

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept (two code meanings; see notes) |
| **Domain** | Maps and traffic |
| **Definition** | Motion of an AI vehicle without its script or physics: the vehicle is placed on its lane and moved by the traffic model. |
| **Spec** | [AI road traffic §5](../../src/architecture/ai-traffic.md); [AI vehicle config](../../src/architecture/ai-vehicle-config.md) |
| **Report** | [03 §4](../reports/03-terminology-audit.md) (row "Kinematic mode / dynamic mode") |
| **Code home** | `crates/opts-world-load/src/traffic.rs:1` (the traffic mode; header says kinematic); `crates/opts-kinematic/src/lib.rs:10` (`DriveCurve`, the torque curve; `acceleration_at` at `:42`) [K] |
| **Evidence** | [K] |
| **Status** | 🟡 Draft. This is the traffic model's mode in code |
| **Open** | Q-AI01 |
| **Aliases** | Kinematic mode |
| **Not to be confused with** | [Dynamic model](#dynamic-model). Also the `opts-kinematic` crate, which is a separate acceleration model (M-0103) and not the traffic mode |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [IDM](#idm), [Agent (simulation)](#agent-simulation) |

---

### Lane

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept |
| **Domain** | Maps and traffic |
| **Definition** | A directed unit of the traffic graph, built from one OMSI `[path]`, that an agent moves along. Lanes form the lane graph. |
| **Spec** | [Path (`.sli` and `.sco`)](../../src/formats/text/sli.md); [Lane kinds](../../src/simulation/lane-kinds.md); [AI road traffic §3](../../src/architecture/ai-traffic.md) |
| **Report** | [03 Terms](../reports/03-terminology-audit.md) (row "Lane (OPTS)", 110 / 327 uses; homonym 13 "Lane vs path") |
| **Code home** | `crates/opts-traffic-lanes/src/graph/segment.rs:11` (`LaneSegment`), `crates/opts-traffic-lanes/src/graph/ids.rs:5` (`LaneId`), `crates/opts-traffic-lanes/src/graph.rs:39` (`LaneGraph`) [K]; `crates/opts-traffic/src/source/segments.rs:141` (`segments_from_tile`) [K] |
| **Evidence** | [K]; mapping from paths [C] (AI road traffic §3.1, 42 maps, 2026-10-11) |
| **Status** | 🟡 Draft |
| **Open** | Q-AI07 (unconnected lane ends), Q-AI06 (negative-length splines) |
| **Aliases** | Traffic lane (informal) |
| **Not to be confused with** | [Path](#path), the OMSI unit a lane is built from. One path can give more than one lane: a two-way path gives two directed lanes [K] (`ai-traffic.md` §3.1, `LaneGraph::build`) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Route](#route), [Conflict zone](#conflict-zone), [Lane graph and lane kind](#lane) |

Lane graph:

- Lanes join where one end meets another start, by position and heading. Joins are geometric; OMSI names no successor [C] (`sco` and `tiles` specs, and AI road traffic §3.1).
- On 42 maps, a median of 92 % of road lanes have a successor (range 71 to 99.6 %) [C] (AI road traffic §3.1, 2026-10-11). The spec gives a 0.25 m join tolerance; the code default `position_tolerance` is 0.75 m (`crates/opts-traffic-lanes/src/graph/lane.rs:72`) [K]. The two differ ❓ (see the disagreements list).
- The graph is built per loaded tile set and rebuilt when tiles stream in or out [K] (`opts-world-load`, traffic module).

Lane kind:

- The traffic graph's enum has three kinds: `Road`, `Pedestrian` and `Rail` [K] (`crates/opts-traffic-lanes/src/graph/ids.rs:9`). The lane-kind page describes a bike kind and an aircraft type; the traffic graph has no such kinds ❓ (see the disagreements list).
- Path types in the `.sli` and `.sco` pages are `0` road, `1` pedestrian, `2` rail [C] (spec). The lane-kind page adds `3` aircraft [C] (lane-kind page). The two spec readings differ.

---

### Light map

| Field | Value |
| :--- | :--- |
| **Kind** | File, `tile_<x>_<y>.map.LM.bmp` |
| **Domain** | Maps and traffic |
| **Definition** | A baked 256 by 256 light and shadow bitmap for one tile's terrain. |
| **Spec** | [Map tiles](../../src/formats/map/tiles.md) |
| **Report** | [01](../reports/01-installation-inventory.md) (not counted by name); tiles spec: 10,546 files, 2026-11-29 [C] |
| **Code home** | `-` (no match for `LM.bmp` in `crates/**/*.rs`, checked 2026-12-14) |
| **Evidence** | [C] (count and size, tiles spec, 10,546 files, 2026-11-29); [H] (24-bit BMP header); [K] (absence) |
| **Status** | ⚪ Not used in code. OPTS has no reader for `.LM.bmp`; the orientation is ❓ (Q-M07) |
| **Open** | Q-M07 |
| **Aliases** | `.LM.bmp`, terrain light map |
| **Not to be confused with** | [Water](#water) texture files (`water_bump.bmp`), which are per map, not per tile |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Tile](#tile), [Terrain](#terrain) |

---

### Line

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI term |
| **Domain** | Maps and traffic |
| **Definition** | A numbered bus or tram service. Its `.ttl` file holds its tours. |
| **Spec** | [Timetable (text)](../../src/formats/text/timetable.md) (`.ttl`); [Timetable files](../../src/formats/map/timetables.md) |
| **Report** | [03 Terms](../reports/03-terminology-audit.md) (row "Line (OMSI `.ttl`)") |
| **Code home** | `crates/opts-omsi-timetable/src/line.rs:18` (`TtTour`), `crates/opts-omsi-timetable/src/query.rs:48` (`tour(line_file, tour)`) [K]. The code keeps the line as the file name, not as a type |
| **Evidence** | [C] (line files, 2026-10-19 text spec: 970 files in 47 folders); [K] |
| **Status** | 🟡 Draft |
| **Open** | Q-T03, Q-TT-03 |
| **Aliases** | `.ttl` (line file); line string on displays |
| **Not to be confused with** | [Route](#route) (lane sequence in OPTS); [Course](#course) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Tour](#tour), [Trip](#trip), [Run](#run) |

---

### Map

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI concept (folder) |
| **Domain** | Maps and traffic |
| **Definition** | A folder `maps/<Map>/` that holds the map's `global.cfg`, its tiles and its list, timetable and overlay files. |
| **Spec** | [Map readme](../../src/formats/map/README.md); [Map manifest](../../src/formats/map/global-cfg.md) |
| **Report** | [01 extension table](../reports/01-installation-inventory.md): 47 map folders, each with a `global.cfg`, 2026-11-27 [C] |
| **Code home** | `crates/opts-omsi-map/src/formats/map/global.rs:66` (`MapManifest`) [K] |
| **Evidence** | [C] |
| **Status** | 🟢 Specified (folder rule) |
| **Open** | Q-I04 (add-on dependencies; no manifest exists) |
| **Aliases** | Map folder (`maps/<Map>/`) |
| **Not to be confused with** | [Chrono](#chrono) (a dated overlay inside a map) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Map manifest](#map-manifest), [Tile](#tile) |

Notes:

- The global spec counts 46 `global.cfg` files including `template/NewMap` (2026-10-04) [C]. Report 01 counts 47 map folders on 2026-11-27 [C]. The difference is a date and scope difference that is not yet reconciled.

---

### Map manifest

| Field | Value |
| :--- | :--- |
| **Kind** | File, `global.cfg` |
| **Domain** | Maps and traffic |
| **Definition** | The text file that names a map, lists its tiles and ground layers, and gives its seasons, density curves and spawn points. |
| **Spec** | [`global.cfg`, `laststn.osn`, `.dsc`](../../src/formats/map/global-cfg.md) |
| **Report** | [04 Reference relations](../reports/04-reference-graph.md) (`[map]` 14,459 of 16,523 resolved; 2026-11-27) |
| **Code home** | `crates/opts-omsi-map/src/formats/map/global.rs:116` (`MapManifest::parse`) [K] |
| **Evidence** | [C] (keyword census, 2026-10-04); [C] (04, 2026-11-27) |
| **Status** | 🟡 Draft. Structure is verified; value meanings are partly ❓ |
| **Open** | Q-G01 (`[groundtex]` numbers, high priority), Q-G04 and ISS-105 (tile count), Q-G05 (`[worldcoordinates]`, `[realrail]`), Q-G08 (start time) |
| **Aliases** | `global.cfg`, `[map]` (tile list) |
| **Not to be confused with** | [Saved situation](#saved-situation) (the `.osn` file) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Map](#map), [Tile](#tile), [Traffic density](#traffic-density) |

Notes:

- The file is UTF-16LE with BOM in most cases, and the encoding must be detected per file [C] (spec, 42 of 46 files).
- Listed tiles: the spec states 11,471 of 16,639 listed tiles exist (2026-10-04) [C]. Report 04 counts 14,459 of 16,523 across the 47 folders (2026-11-27) [C]. **Both are reported. The count is under re-count (ISS-105); neither is adopted here.**
- The `[entrypoints]` block holds spawn points; its records are 12 lines each [C] (spec, 43 of 43 files). The meaning of several fields is ❓ (Q-G03).
- `[worldcoordinates]` marks tiles that use Web-Mercator coordinates [C] (spec, 8 files, 2026-10-04). It does not decide whether object heights are absolute [C] (tiles spec, 2026-10-17). This conflicts with the 300 m tile size on [Tile](#tile).

---

### Path

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI term (keyword `[path]`) |
| **Domain** | Maps and traffic |
| **Definition** | A typed sub-spline inside a profile or scenery object that a kind of traffic may use, with a width and a direction. |
| **Spec** | [Profile and path (`.sli`)](../../src/formats/text/sli.md#path); [Scenery object](../../src/formats/text/sco.md) (paths section) |
| **Report** | [03 Terms](../reports/03-terminology-audit.md) (row "Path (OMSI `[path]`)", homonym 13) |
| **Code home** | `crates/opts-omsi-scenery/src/formats/scenery/sli.rs:61` (`SplinePath`), `crates/opts-omsi-scenery/src/formats/scenery/sco/data.rs:69` (`ScoPath`) [K] |
| **Evidence** | [C] (path counts in `sli` spec, 2026-10-04: 14,058 `[path]` keywords); [K] |
| **Status** | 🟡 Draft |
| **Open** | Q-SLI-003 (sixth value of `[path_2]`), Q-SCO-006 (indicator value 1), Q-SCO-007 |
| **Aliases** | `[path]`, `[path_2]` |
| **Not to be confused with** | [Lane](#lane) (the traffic-graph unit built from paths); the path-reader word in the `.bus` format is a different word |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Profile](#profile), [Spline](#spline), [Traffic rule](#traffic-rule) |

Notes:

- `[path]` type `0` is road traffic, `1` pedestrians, `2` rail [C] (sli and sco specs). The lane-kind page adds `3` aircraft [C] (see [Lane](#lane)).
- Path connectivity is geometric. The file names no successor [C] (sco spec).
- Traffic rules address a path by its index in file order, counting paths of every type [C] (tiles spec, M-0049 census, 2026-10-11).

---

### Population lists

| Field | Value |
| :--- | :--- |
| **Kind** | File group (plain line lists) |
| **Domain** | Maps and traffic |
| **Definition** | Plain text files in a map folder that name the pedestrians, drivers, parked vehicles and number plates the map can use. |
| **Spec** | [Map Lists & Calendars](../../src/formats/map/lists.md) (`humans.txt`, `drivers.txt`, `parklist_p.txt`, `registrations.txt`); [Humans (`.hum`)](../../src/formats/text/humans.md) |
| **Report** | [04 Reference relations](../reports/04-reference-graph.md) (`humans.txt` and `drivers.txt`: 692 of 692 and 108 of 108 resolved; `parklist_p.txt`: 625 of 625; 2026-11-27) |
| **Code home** | `crates/opts-world-load/src/job/parked.rs:7` (`parklist`, reads `parklist_p.txt`) [K]; the `.hum` reader is `crates/opts-omsi-text/src/formats/humans/mod.rs` (a different file from `humans.txt`) [K]; readers for `humans.txt`, `drivers.txt` and `registrations.txt` not located by grep (2026-12-14) ❓ |
| **Evidence** | [C] (04, 2026-11-27); [K] |
| **Status** | 🟡 Draft |
| **Open** | Q-L06 (draw uniformity, `_1` and `_2` lists) |
| **Aliases** | `parklist_p_1.txt`, `parklist_p_2.txt`; `Registrations.org` (not specified) |
| **Not to be confused with** | [Ailist](#ailist) (AI vehicles) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Scenery object](#scenery-object), [Map](#map) |

Notes:

- A faulty entry in `humans.txt`, `drivers.txt` or `parklist_p.txt` stops the map from loading [C] (lists spec, citing the community wiki 📚 for the wording; the load failure is stated by the wiki). Treat as 📚 only.

---

### Profile

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI term |
| **Domain** | Maps and traffic |
| **Definition** | The cross-section of a road, footpath, rail or other strip, stored as one `.sli` file, that is extruded along a spline. |
| **Spec** | [Profile (`.sli`)](../../src/formats/text/sli.md) |
| **Report** | [03 §5](../reports/03-terminology-audit.md) (homonym 12, "Spline / Profile / Path") |
| **Code home** | `crates/opts-omsi-scenery/src/formats/scenery/sli.rs:99` (`SplineProfile`), `:15` (`SplineHeightProfile`), `:39` (`SplineProfilePoint`); `SplinePath` at `:61` [K] |
| **Evidence** | [C] (`sli` spec, 2026-10-04: 15,825 `.sli` under `Splines/` per report 01, 2026-11-27) |
| **Status** | 🟡 Draft |
| **Open** | Q-SLI-003 |
| **Aliases** | `.sli`, `[profile]`, `[heightprofile]` |
| **Not to be confused with** | [Spline](#spline) (what the editor lays); [Path](#path) (the typed sub-spline inside a profile) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Spline](#spline), [Path](#path), [Terrain](#terrain) |

Notes:

- Report 01 counts 16,878 `.sli` files in the install and 15,825 under `Splines/` (2026-11-27) [C]. The two figures use different scopes; both are reported.
- The tiles spec says profiles carve the terrain (2026-10-17). The carving code is in `crates/opts-world-load/src/tile_ground.rs:1` (terrain mesh carved under the drawn ground) [K]; the 1 m depth is not checked in code ❓. This is OPTS behaviour, not OMSI.

---

### Prt

| Field | Value |
| :--- | :--- |
| **Kind** | File, `tile_<x>_<y>.map.prt` |
| **Domain** | Maps and traffic |
| **Definition** | A text list, per tile, of the object files that the tile uses, with two integers per record. Its use is not known. |
| **Spec** | [Map tiles](../../src/formats/map/tiles.md) (`.map.prt`) |
| **Report** | [01](../reports/01-installation-inventory.md): 16,071 files (2026-11-27; 16,060 `tile_<x>_<y>.map.prt` plus 11 other names, 2026-11-29 re-count); [02](../reports/02-format-coverage.md): 13,344 (2026-10-04 inventory); tiles spec: 16,060 (4,023 empty), 2026-11-29 (13,341 earlier, not reproduced ❓) |
| **Code home** | `-` (no reader for `.map.prt`: grep of `crates/**/*.rs` finds no such extension, checked 2026-12-14; `timeline.prt.cfg` is referenced only by tests) |
| **Evidence** | [H] (record layout in the spec); [C] (counts, three dates) |
| **Status** | 🔴 Not specified as a read file, and no reader by grep. The tiles spec gives a layout; the purpose is ❓ |
| **Open** | Q-M08 (`.prt` and `.surf`); ISS-102 (trace the tile loader) |
| **Aliases** | `.prt` (the spec also calls it a cache index ❓) |
| **Not to be confused with** | [Timeline cache](#chrono) (`timeline.prt.cfg`) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Tile](#tile) |

Notes:

- Record layout: a path, two equal integers that look like Unix time stamps, and `-1` [H] (tiles spec). Whether it is a cache is ❓.
- Report 01's 2026-11-29 re-count explains 16,071 as 16,060 tile files plus 11 other names. Report 02's 13,344 is an older inventory figure and is not reconciled.

---

### RAPTOR

| Field | Value |
| :--- | :--- |
| **Kind** | Algorithm (passenger journey routing) |
| **Domain** | Maps and traffic |
| **Definition** | A round-based public transport routing algorithm. It is not implemented in OPTS. |
| **Spec** | - |
| **Report** | [03 Terms](../reports/03-terminology-audit.md) (row "RAPTOR": "Planned for `opts-sim`", no code) |
| **Code home** | - (grep for `raptor` in `crates/` returns nothing, 2026-11-27) [K] |
| **Evidence** | [K] (absence); roadmap example, [roadmap phase 10](../../src/roadmap/phase-10/README.md) line 61 |
| **Status** | ⚪ Not started. The only plan is an example in a roadmap item, with the vehicle routing implemented as Dijkstra ([Route](#route)) |
| **Open** | Passenger journey routing is open (roadmap item text) |
| **Aliases** | - |
| **Not to be confused with** | [Route](#route) (vehicle routing by Dijkstra, implemented) |
| **Verified** | 2026-12-14, code, glossary editor |
| **Related** | [Timetable](#timetable) |

---

### Route

| Field | Value |
| :--- | :--- |
| **Kind** | Homonym (three meanings in the corpus and the code) |
| **Domain** | Maps and traffic |
| **Definition** | In OPTS, an ordered list of lanes from one lane to another. In OMSI files, a route is an IBIS entry, not a lane list. |
| **Spec** | [Hof](../../src/formats/text/vehicles/hof.md) (routes section); [AI road traffic §4](../../src/architecture/ai-traffic.md) |
| **Report** | [03 §5](../reports/03-terminology-audit.md) (conflict 1, adopted: Route is the OPTS lane path) |
| **Code home** | Lane route: `crates/opts-traffic-lanes/src/graph/shortest.rs:8` (`LaneGraph::shortest_route`, Dijkstra by length) [K]; fixed route of a scheduled agent: `crates/opts-traffic/src/agent.rs:83` (`Agent::route`) [K]. IBIS route entry: `crates/opts-omsi-vehicles/src/formats/vehicles/hof.rs:73` (`HofRoute`) [K] |
| **Evidence** | [K] |
| **Status** | 🟡 Draft. The lane sense is implemented; the design page calls the field a later extension (stale, see [Agent](#agent-simulation)) |
| **Open** | Route field: resolved in code; the design page is stale |
| **Aliases** | Lane route, path (informal); IBIS route |
| **Not to be confused with** | [Line](#line) and [Course](#course), the OMSI transit terms. `HofRoute` in code uses the word "route" for an OMSI IBIS entry; that name does not follow the hub's rule and is not changed here |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Lane](#lane), [Trip](#trip), [RAPTOR](#raptor) |

---

### Run

| Field | Value |
| :--- | :--- |
| **Kind** | Transit term |
| **Domain** | Maps and traffic |
| **Definition** | One timed execution of a trip inside a tour: one `[addtrip]` line of a `.ttl` file. |
| **Spec** | [Timetable (text)](../../src/formats/text/timetable.md); [Timetable files](../../src/formats/map/timetables.md) |
| **Report** | [03 Terms](../reports/03-terminology-audit.md) (row "Tour / Run", 11,168 tours and 291,253 runs) |
| **Code home** | `crates/opts-omsi-timetable/src/line.rs:7` (`TtTourTrip`: trip, profile and start minute), `crates/opts-omsi-timetable/src/query.rs:58` (`schedule(line_file, tour, run)`) [K] |
| **Evidence** | [C] (291,253 runs in 46 maps, 2026-10-19, text spec); [K] |
| **Status** | 🟡 Draft |
| **Open** | Q-TT-04 (tour number and the second `[addtrip]` value) |
| **Aliases** | `[addtrip]` entry (OMSI) |
| **Not to be confused with** | [Trip](#trip) (the template); [Tour](#tour) (the sequence of runs) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Tour](#tour), [Timetable](#timetable), [Scheduled traffic](#scheduled-traffic) |

Notes:

- 5,751 of the 291,253 runs have an authored contradiction (an arrival after the next departure). The parser moves the arrival back to the previous departure [C] (text spec, 2026-10-19).

---

### Saved situation

| Field | Value |
| :--- | :--- |
| **Kind** | File, `laststn.osn` and `*.osn` |
| **Domain** | Maps and traffic |
| **Definition** | A state dump of a map: the time, the camera, the player's position and the vehicles with their variables. |
| **Spec** | [`global.cfg`, `laststn.osn`, `.dsc`](../../src/formats/map/global-cfg.md) |
| **Report** | [01 extension table](../reports/01-installation-inventory.md): 29 saved situations in `Situations/`, 79 `.osn` files in total (2026-11-27); [01 census](../reports/01-installation-inventory.md): `laststn.osn` is the autosave, UTF-16 text |
| **Code home** | `crates/opts-omsi-map/src/formats/map/osn.rs:12` (`OsnTime`) [K] |
| **Evidence** | [C] (01, 2026-11-27; spec counts 40 or 45 `laststn.osn` files, 2026-10-04); [K] |
| **Status** | 🟡 Draft. The time block is read; other fields are ❓ |
| **Open** | Q-G07 (fields), Q-G08 (whether OMSI starts a new game at the saved time) |
| **Aliases** | `laststn.osn` (autosave), `.osn` |
| **Not to be confused with** | [Map manifest](#map-manifest) (the static `global.cfg`) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Map](#map) |

Notes:

- The `[time]` block is read by OPTS as the time of day for the map's default start, not the date [K] (`opts-omsi-map` `OsnTime::parse`, per the spec, 2026-10-18). The date is not taken from it because the saved year is outside `[years]` for 13 of 36 maps [C] (spec, 2026-10-18).

---

### Scenery object

| Field | Value |
| :--- | :--- |
| **Kind** | File, `.sco` |
| **Domain** | Maps and traffic |
| **Definition** | The definition of one placed object: meshes, materials, collision, traffic paths, traffic-light timing, scripts and sounds. Tiles place it by path. |
| **Spec** | [Scenery object (`.sco`)](../../src/formats/text/sco.md) |
| **Report** | [01](../reports/01-installation-inventory.md): 61,094 `.sco` files (2026-11-27); [02](../reports/02-format-coverage.md): 50,499 (2026-10-04) |
| **Code home** | `crates/opts-omsi-scenery/src/formats/scenery/sco/record.rs:7` (`SceneryObject`), `crates/opts-omsi-scenery/src/formats/scenery/sco/data.rs:69` (`ScoPath`) [K] |
| **Evidence** | [C] (spec census, 2026-10-04 and 2026-10-17); [K] |
| **Status** | 🟢 Specified |
| **Open** | Q-SCO-005 (stop-line parameters), Q-SCO-006, Q-SCO-007 |
| **Aliases** | `.sco`, scenery |
| **Not to be confused with** | [Tile](#tile) (the map square that places it); [Profile](#profile) (the strip definition used by splines) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Path](#path), [Traffic light program](#traffic-light-program), [Terrain](#terrain) |

Notes:

- The `.sco` file count differs between report 01 (61,094) and the spec census (50,499). Both are reported, dated. Not reconciled.
- Objects with a `[splinehelper]` or `[absheight]` use an absolute height; the rest use a height relative to the terrain [C] (tiles spec, 30,000 placements of Berlin-Spandau, 2026-10-17).

---

### Scheduled traffic

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept |
| **Domain** | Maps and traffic |
| **Definition** | AI vehicles that follow a timetable run: a fixed lane route, stops with dwell times, and a departure time. |
| **Spec** | [Timetable files](../../src/formats/map/timetables.md); [AI road traffic §8](../../src/architecture/ai-traffic.md) |
| **Report** | [03 §4](../reports/03-terminology-audit.md) (not separately listed) |
| **Code home** | `crates/opts-traffic/src/agent/stops.rs:26` (`StopPoint`), `:78` (`set_route`), `:92` (`push_stop`) [K]; `crates/opts-world-load/src/traffic/scheduled/plan.rs` [K]; `crates/opts-traffic-schedule` (timetable logic for scheduled vehicles, per its crate description; `tour_runs_on` at `crates/opts-traffic-schedule/src/days.rs:15`) [K]; test `crates/opts-traffic/tests/agent/scheduled/routes.rs` [K] |
| **Evidence** | [K] |
| **Status** | 🟡 Draft. Implemented for the traffic model; the design page still lists it as a later extension (stale) |
| **Open** | Q-TT-06 (stop detection by OMSI), Q-TT-05 (`GetTTDelay`) |
| **Aliases** | Scheduled AI; scheduled vehicle |
| **Not to be confused with** | [Unscheduled traffic](#unscheduled-traffic) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Run](#run), [Stop](#stop), [Despawn and spawn disc](#despawn-and-spawn-disc) |

---

### Signal route

| Field | Value |
| :--- | :--- |
| **Kind** | File, `signalroutes.cfg` |
| **Domain** | Maps and traffic |
| **Definition** | The rail signal routes a map defines, as lists of signal IDs and entries. |
| **Spec** | [Map Lists & Calendars](../../src/formats/map/lists.md) |
| **Report** | [01](../reports/01-installation-inventory.md) (not counted by name); lists spec: 41 files, 5 to 6 non-empty, 2026-10-04 [C] |
| **Code home** | `-` (no reader for `signalroutes.cfg` found by grep of `crates/**/*.rs`, checked 2026-12-14) |
| **Evidence** | [C] (lists spec, 2026-10-04) |
| **Status** | ⚪ Not used in code. Field meanings ❓ (Q-L05) |
| **Open** | Q-L05 |
| **Aliases** | `[signalroute]` |
| **Not to be confused with** | [Traffic light program](#traffic-light-program) (road signal programs in `.sco`) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Scenery object](#scenery-object) |

---

### Spline

| Field | Value |
| :--- | :--- |
| **Kind** | Editor term |
| **Domain** | Maps and traffic |
| **Definition** | A segment of a road, rail or other line that the map editor lays, with its position, heading and length, placed in a tile. |
| **Spec** | [Map tiles, `[spline]`](../../src/formats/map/tiles.md) |
| **Report** | [03 §5](../reports/03-terminology-audit.md) (conflict 12) |
| **Code home** | `crates/opts-omsi-map/src/formats/map/tile.rs:39` (`MapTile`, including its splines) [K] |
| **Evidence** | [C] (spline census in the tiles spec, 2026-10-04: 672,827 `[spline]` uses in 8,576 files); [K] |
| **Status** | 🟡 Draft. The axis order of the fields is marked by the spec as Mutation Kit 2 verified; no test ID is given, so it is ❓ (ISS-098) |
| **Open** | Q-M02 (axis order, ❓ until a test ID is found), Q-M10 |
| **Aliases** | `[spline]`, `[spline_h]` (with a height profile ❓) |
| **Not to be confused with** | [Profile](#profile) (the cross-section a spline is extruded with); [Path](#path) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Profile](#profile), [Path](#path), [Tile](#tile) |

Notes:

- Spline fields 5 to 7 are in the order horizontal X, vertical Z, horizontal Y. The object fields are in the order X, Y, Z [C] (spec census of 26,118 records, 2026-10-04); the spec says this was verified by a mutation test, with no test ID ❓ (ISS-098).

---

### Stop

| Field | Value |
| :--- | :--- |
| **Kind** | Transit term (homonym) |
| **Domain** | Maps and traffic |
| **Definition** | A place where a scheduled vehicle stops for passengers, identified by a station number from the stop list. |
| **Spec** | [Timetable (text)](../../src/formats/text/timetable.md) (`Busstops.cfg`, `[station_typ2]`) |
| **Report** | [03 §5](../reports/03-terminology-audit.md) (the strategy lists "Stop" as a homonym to resolve) |
| **Code home** | `crates/opts-traffic/src/agent/stops.rs:26` (`StopPoint`: station, lane, position, minimum dwell) [K]; `crates/opts-omsi-timetable/src/busstops.rs:25` [K] |
| **Evidence** | [C] (5,506 stops, 2026-10-19 text spec); [K] |
| **Status** | 🟡 Draft |
| **Open** | Q-TT-06 |
| **Aliases** | Station (in trip files); stop point (code) |
| **Not to be confused with** | [Busstop](#busstop) (the scenery object and the stop record); stop line (`[traffic_light_stop]`, a traffic light term in `.sco`); [Dwell time](#dwell-time) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Run](#run), [Trip](#trip) |

---

### Terrain

| Field | Value |
| :--- | :--- |
| **Kind** | File, `tile_<x>_<y>.map.terrain` |
| **Domain** | Maps and traffic |
| **Definition** | A binary grid of heights for one tile, with 61 by 61 values in metres. |
| **Spec** | [Map tiles](../../src/formats/map/tiles.md) (`.map.terrain`) |
| **Report** | [01](../reports/01-installation-inventory.md): 14,974 files (2026-11-27; 14,967 `tile_<x>_<y>.map.terrain`, 2026-11-29 re-count); [02](../reports/02-format-coverage.md): 12,277 (2026-10-04); tiles spec: 14,967 files, all 14,888 bytes, 2026-11-29 (12,273 earlier, not reproduced ❓) |
| **Code home** | `crates/opts-omsi-map/src/formats/map/terrain.rs` [K] |
| **Evidence** | [C] (file size, tiles spec, 2026-11-29); [H] (layout); [K] |
| **Status** | 🟡 Draft. Layout verified in the spec; the cell size is ❓ (Q-M01) |
| **Open** | Q-M01 (cell size and origin), ISS-098 |
| **Aliases** | Height grid, `.terrain` |
| **Not to be confused with** | [Light map](#light-map); [Water](#water) (surface level, not ground) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Tile](#tile), [Profile](#profile) |

Notes:

- The layout is a 32-bit count of 60 (cells per side), then 61 by 61 floats in metres, row-major [C] (2,000 files checked, tiles spec). The 5 m cell size is an inference ❓ (Q-M01).

---

### Tile

| Field | Value |
| :--- | :--- |
| **Kind** | File, `tile_<x>_<y>.map` (and companion files) |
| **Domain** | Maps and traffic |
| **Definition** | One map square, listed in the map manifest, stored as a keyword text file with its terrain, water and light-map companions. |
| **Spec** | [Map tiles](../../src/formats/map/tiles.md) |
| **Report** | [01](../reports/01-installation-inventory.md): 18,309 `.map` files on disk (2026-11-27; the content count gives 18,307); [04](../reports/04-reference-graph.md): listed-tile resolution (see [Map manifest](#map-manifest)) |
| **Code home** | `crates/opts-omsi-map/src/formats/map/tile.rs:39` (`MapTile`), `crates/opts-omsi-map/src/formats/map/tile/rules.rs:43` (`MapTrafficRule`) [K] |
| **Evidence** | [C]; [K]; the tile size claim is ❓ (below) |
| **Status** | 🟡 Draft. Structure verified in the corpus; many field meanings unverified (11 open rows, [02](../reports/02-format-coverage.md)) |
| **Open** | Q-M01 (tile size and origin; ❓ ISS-098), Q-M03, Q-M05, Q-M09, ISS-105 (count), ISS-107 (`.map` 18,309 against 18,307) |
| **Aliases** | `.map`, tile file, map tile |
| **Not to be confused with** | [Chrono](#chrono) overlay tiles, which are diffs of a base tile; the generic word "tile" in code, which does not always mean this |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Terrain](#terrain), [Water](#water), [Light map](#light-map), [Prt](#prt), [Map manifest](#map-manifest) |

Notes:

- **Tile size.** The spec states that tile size is 300 m square with the origin at the south-west corner, and labels it ✅ "confirmed by Mutation Kit 2" (`tiles.md`, Q-M01). No test ID is given, so this is ❓ (ISS-098). The same spec measures about 300 m on maps without the `[worldcoordinates]` flag, about 372 m on Berlin-Spandau and 382.8 m on Wuppertal 639, and ties the flagged maps to Web-Mercator tiles [C] (tiles spec, 2026-10-11, with the 2026-10-17 note). The 300 m figure is therefore not a universal definition.
- **Tile count, under re-count (ISS-105).** The spec says 11,471 of 16,639 listed tiles exist (2026-10-04) [C]. Report 04 says 14,459 of 16,523 (2026-11-27) [C]. The 18,309 `.map` files on disk (report 01) include chrono overlay tiles; the spec counts 2,626 overlay tiles in 494 entries [C] (2026-10-17). A count that separates base from overlay tiles is needed. **Neither figure is adopted here.**
- Object records in version 14 hold a path, an ID, a position, a rotation, pitch, roll and a list of string variables [C] (tiles spec, 3,002,917 `[object]` uses).
- The file's `[spline]` records are placed on the tile where they start. The tiles spec says OPTS carves terrain under a spline from the tile and its eight neighbours (Q-M10, 2026-10-16). Not re-checked in code ❓.
- `.o3d.hole` (147 in the spec, 2026-10-04; 260 in report 01, 2026-11-27) and `.surf` (1,280 in the spec, 2026-10-04) are companion files. Not mapped to a reader.

---

### Time factor

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept |
| **Domain** | Maps and traffic |
| **Definition** | The multiplier of a traffic group's density for the session's hour and day, from its time curve. |
| **Spec** | [AI road traffic (density model)](../../src/architecture/ai-traffic.md); [Map Lists & Calendars](../../src/formats/map/lists.md) (`unsched_trafficdens.txt`) |
| **Report** | - |
| **Code home** | `crates/opts-traffic-density/src/density.rs:27` (`DensityCurve::at`, hour wraps modulo 24, at `:31`) [K] |
| **Evidence** | [K]; the curve's day-type rule is [C] (lists spec, 2026-10-04) |
| **Status** | 🟡 Draft |
| **Open** | Q-AI08 (hours beyond 24: `TH_Wald` has 25.000), Q-AI04 |
| **Aliases** | Density curve, time curve |
| **Not to be confused with** | [Traffic density](#traffic-density) (the per-lane value); [Holidays](#holidays) (the calendar) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Traffic density](#traffic-density), [Unscheduled traffic](#unscheduled-traffic) |

---

### Timetable

| Field | Value |
| :--- | :--- |
| **Kind** | Transit term |
| **Domain** | Maps and traffic |
| **Definition** | The scheduled service of a map: the lines, trips, stops and links that describe when and where buses or trams run. |
| **Spec** | [Timetable files (map)](../../src/formats/map/timetables.md); [Timetable (text)](../../src/formats/text/timetable.md); [Chrono](../../src/formats/map/chrono.md) |
| **Report** | [03 Terms](../reports/03-terminology-audit.md) (row "TTData") |
| **Code home** | `crates/opts-omsi-timetable/src/load.rs:28` (`Timetables::load_dir`) [K] |
| **Evidence** | [C] (counts below); [K] |
| **Status** | 🟡 Draft |
| **Open** | Q-T01, Q-T02 (profile semantics and station index base, both high priority in the spec), GTFS-Q02 |
| **Aliases** | - |
| **Not to be confused with** | [TTData](#ttdata) (the file set); [Trip](#trip); [Scheduled traffic](#scheduled-traffic) (the vehicles that run it) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Run](#run), [Tour](#tour), [Stop](#stop), [GTFS](#gtfs) |

Notes:

- Counts differ by source and date, and are not reconciled. **All three are reported.** Report 01 (2026-11-27): 12,144 `.ttp`, 1,620 `.ttl`, 7,232 `.ttr` in the whole install [C]. Text spec (2026-10-19): 970 line files, 10,401 trip files, 6,855 track files in 47 `TTData` folders, 291,253 runs [C]. Map timetable spec (2026-10-04): 8,293 `.ttp`, 1,321 `.ttl`, 3,588 `.ttr` [C]. The ISS-107 list does not cover these, so they are an open count question.

---

### TTData

| Field | Value |
| :--- | :--- |
| **Kind** | Folder and file set |
| **Domain** | Maps and traffic |
| **Definition** | The folder of a map (or a chrono entry) that holds its timetable files: stop list, station links, line, trip and track files. |
| **Spec** | [Timetable files (map)](../../src/formats/map/timetables.md); [Timetable (text)](../../src/formats/text/timetable.md) |
| **Report** | [03 Terms](../reports/03-terminology-audit.md) (row "TTData", 129 / 163 uses) |
| **Code home** | `crates/opts-omsi-timetable/src/load.rs:28` [K] |
| **Evidence** | [C] (file kinds, spec 2026-10-04 and 2026-10-19) |
| **Status** | 🟡 Draft |
| **Open** | Q-T04 (track and link field meanings), Q-TT-07 |
| **Aliases** | `TTData/` |
| **Not to be confused with** | [Timetable](#timetable) (the service); the chrono `TTData` replaces the map's files file by file [C] (chrono spec) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Busstop](#busstop), [Trip](#trip), [Line](#line), [Chrono](#chrono) |

The files:

- `Busstops.cfg`: the stop list. Each record gives a name, a number, a station ID and a standing time [C] (text spec).
- `StnLinks.cfg`: station links. Each link gives its length in metres, its two station IDs and its pieces of path [C] (text spec). 1,970 of 1,981 bus trips with links have a link for each neighbouring stop pair [C] (2026-10-19).
- `.ttl`: [Line](#line) files, holding [tours](#tour) and their [runs](#run).
- `.ttp`: [Trip](#trip) files.
- `.ttr`: [Track](#ttdata) files for rail paths. The fields are not known ❓ (Q-T04). Rail timetables are not covered by the GTFS notes.

---

### Tour

| Field | Value |
| :--- | :--- |
| **Kind** | Transit term |
| **Domain** | Maps and traffic |
| **Definition** | A named sequence of runs that one vehicle group drives, inside a line file. |
| **Spec** | [Timetable (text)](../../src/formats/text/timetable.md) (`[newtour]`) |
| **Report** | [03 Terms](../reports/03-terminology-audit.md) (row "Tour / Run") |
| **Code home** | `crates/opts-omsi-timetable/src/line.rs:18` (`TtTour`: name, vehicle group, number, trips) [K] |
| **Evidence** | [C] (11,168 tours, 2026-10-19, text spec); [K] |
| **Status** | 🟡 Draft |
| **Open** | Q-T03 (tour number), GTFS-Q02 (how OMSI assigns the days of a tour) |
| **Aliases** | `[newtour]`; "day-type name" in the tour line |
| **Not to be confused with** | [Run](#run), [Trip](#trip) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Line](#line), [Timetable](#timetable) |

Notes:

- OPTS reads the day types from the words of the tour name (`tour_runs_on`, `crates/opts-traffic-schedule/src/days.rs:15` [K]; text spec, M-0155). Berlin-Spandau keeps all days in one line file and names tours such as `Mo-Fr 6` [C]. How OMSI decides the days is ❓ (GTFS-Q02; holidays, Q-TT-09).

---

### Traffic density

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI concept (a path rule and a list of group factors) |
| **Domain** | Maps and traffic |
| **Definition** | How many AI vehicles a path should carry for a group, given by a `trafficdensity` rule on the path, the group's default, and the group's time factor. |
| **Spec** | [Map tiles, `[rule]`](../../src/formats/map/tiles.md); [Map Lists & Calendars](../../src/formats/map/lists.md) |
| **Report** | [03 Terms](../reports/03-terminology-audit.md) (row "Traffic density rule", 21 / 25 uses) |
| **Code home** | `crates/opts-traffic-density/src/density.rs:61` (`LaneDensity`); `crates/opts-world-load/src/traffic.rs:46` (`METRES_OF_LANE_PER_VEHICLE` 80.0), used at `crates/opts-world-load/src/traffic/spawn/density.rs:59` [K] |
| **Evidence** | [C] (rule census, 524,909 rules, 2026-10-11, tiles spec); [K] |
| **Status** | 🟡 Draft. The OPTS formula is calibrated to OPTS data, not to OMSI |
| **Open** | Q-AI04 (OMSI's density to vehicles per km), Q-AI10 (meaning of flag `2`), Q-M06 |
| **Aliases** | `trafficdensity` (rule type), density |
| **Not to be confused with** | [Time factor](#time-factor) (the hour multiplier); [Unscheduled traffic](#unscheduled-traffic) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Ailist](#ailist), [Traffic rule](#traffic-rule), [Time factor](#time-factor) |

Notes:

- A `trafficdensity` rule's flag is the index of an AI group in `unsched_vehgroups.txt` [C] (297,493 of 297,493 rules in range, 2026-10-17). A value of `0` means the path never spawns that group [C] (tiles spec; the wiki reading is 📚).
- The target is the lane length in a 320 m disc divided by 80 m per vehicle [K] (`crates/opts-world-load/src/traffic/spawn/density.rs:43,59`). The 80 m is OPTS's calibration, not an OMSI value ❓ (Q-AI04).

---

### Traffic light program

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI concept |
| **Domain** | Maps and traffic |
| **Definition** | A repeating sequence of light phases on a junction object, which each controlled path refers to by index. |
| **Spec** | [Scenery object, traffic lights](../../src/formats/text/sco.md); [Scenery scripts](../../src/formats/text/scenery-scripts.md) |
| **Report** | - |
| **Code home** | `crates/opts-signals/src/lib.rs:31` (`Aspect::from_state`; the crate description: traffic-light programs and the aspect each instant shows) [K]. The design page's `opts_traffic::signals` module is not checked here ❓ |
| **Evidence** | [C] (phase blocks: 71,502 `[phase]` uses in the `sco` census, 2026-10-04); [K] |
| **Status** | 🟡 Draft. Phase state codes are partly decoded |
| **Open** | Q-SCO-005 (`[traffic_light_stop]` and `[traffic_light_jump]`), Q-AI05 (how AI drivers treat yellow) |
| **Aliases** | `[traffic_light]`, `[phase]`, `[use_traffic_light]` |
| **Not to be confused with** | [Signal route](#signal-route) (rail) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Path](#path), [Scenery object](#scenery-object), [Conflict zone](#conflict-zone) |

Notes:

- `[use_traffic_light]` applies to the next path only [C] (sco spec, M-0049 census, 2026-10-11).
- Phase codes `0` to `2` are red, `3` to `5` red and yellow, `6` to `8` green, `9` to `11` yellow [C] (AI road traffic Q-AI05, from the scenery script that reads them). The code's `Aspect::from_state` maps `0` to `5` to stop, `6` to `8` to go and `9` to `11` to yellow (`crates/opts-signals/src/lib.rs:31-37`) [K]; the code does not split `0` to `5` into red and red-yellow.

---

### Traffic rule

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI concept (a `[rule]` block in a tile) |
| **Domain** | Maps and traffic |
| **Definition** | A rule in a tile that applies to one path of a spline or object: a speed limit, a priority, a density, or a vehicle-type restriction. |
| **Spec** | [Map tiles, `[rule]`](../../src/formats/map/tiles.md) |
| **Report** | [03 Terms](../reports/03-terminology-audit.md) (row "Traffic density rule") |
| **Code home** | `crates/opts-omsi-map/src/formats/map/tile/rules.rs:24` (`RuleKind`), `:43` (`MapTrafficRule`) [K]; applied to lanes by `crates/opts-traffic-lanes/src/graph/lane_rules.rs:33` (`LaneRules::allows`) [K] and `crates/opts-traffic/src/source/segments.rs:141` [K] |
| **Evidence** | [C] (524,909 rules over 13,184 tiles, 2026-10-11); [K] |
| **Status** | 🟡 Draft. Rule meanings are `[M]`-free: the vehicle-type reading is a project lead decision (2026-10-19), not confirmed in OMSI ❓ |
| **Open** | Q-M06 (resolved in the spec for overlays), Q-AI10 (flag `2`) |
| **Aliases** | `[rule]`, rule types `speedlimit`, `priority`, `trucks`, `bus`, `no_cars`, `overtaking_prohib`, `trafficdensity` |
| **Not to be confused with** | [Traffic density](#traffic-density) (one rule type); the community wiki's rule tab 📚 |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Path](#path), [Lane](#lane) |

Notes:

- Counts by type over the corpus: `trafficdensity` 342,849, `speedlimit` 83,072, `priority` 74,143, `trucks` 13,088, `overtaking_prohib` 6,329, `no_cars` 3,297, `bus` 2,131 [C] (AI road traffic §3.3, 2026-10-11).
- A speed limit is in km/h [C]. A priority is `192` or `64`, and `192` is the higher [C] (corpus probe, M-0049). The OMSI effect of `192` is ❓ (not tested in OMSI).
- The vehicle-type rules are read as a whitelist for AI vehicles only, per the project lead's reading (2026-10-19). OPTS's `LaneRules::allows` implements that reading [K] (`crates/opts-traffic-lanes/src/graph/lane_rules.rs:33`). The reading itself is ❓ for OMSI.

---

### Trip

| Field | Value |
| :--- | :--- |
| **Kind** | Transit term (homonym) |
| **Domain** | Maps and traffic |
| **Definition** | A template of a run's stops and timing profiles, kept in one `.ttp` file. It is not one journey. |
| **Spec** | [Timetable (text), `.ttp`](../../src/formats/text/timetable.md); [Timetable files](../../src/formats/map/timetables.md) |
| **Report** | [03 §5](../reports/03-terminology-audit.md) (conflict 2, adopted: Trip is the template, Run the instance, Tour the sequence) |
| **Code home** | `crates/opts-omsi-timetable/src/query.rs:33` (`trip(name)`), `crates/opts-omsi-timetable/src/model.rs:10` (`Timetables`) [K] |
| **Evidence** | [C] (10,401 trip files, 2026-10-19, text spec); [K] |
| **Status** | 🟡 Draft |
| **Open** | Q-T01, Q-T02 |
| **Aliases** | `.ttp`, trip file |
| **Not to be confused with** | [Run](#run) (one timed use of the trip); [Tour](#tour) (the sequence of runs); [Route](#route) (lane sequence in OPTS) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Line](#line), [Stop](#stop) |

Notes:

- The trip file's first record names the destination text. For rail trips, the first line names a track file [C] (text spec, 3,655 of 3,661 rail-type files).

---

### Unscheduled traffic

| Field | Value |
| :--- | :--- |
| **Kind** | OMSI concept |
| **Domain** | Maps and traffic |
| **Definition** | AI traffic that is spawned by density and groups, without a timetable. |
| **Spec** | [Map Lists & Calendars](../../src/formats/map/lists.md) (`unsched_*.txt`) |
| **Report** | [03 Terms](../reports/03-terminology-audit.md) (row "`unsched_vehgroups.txt`", 13 / 12 uses) |
| **Code home** | `crates/opts-omsi-map/src/formats/map/lists.rs:107` (`parse_unsched_vehgroups`), `crates/opts-omsi-map/src/formats/map/lists/density.rs:89` (`parse_unsched_trafficdens`) [K]; spawn in `crates/opts-world-load/src/traffic/spawn/` (see [Despawn and spawn disc](#despawn-and-spawn-disc)) |
| **Evidence** | [C] (32 `unsched_vehgroups.txt` files with 147 groups; 250 `unsched_trafficdens.txt` with 1,561 groups, 2026-10-11 test); [K] |
| **Status** | 🟡 Draft |
| **Open** | Q-AI09 (variant selection) |
| **Aliases** | Unsched, unscheduled vehicle group (UVG, the tutorial's term) |
| **Not to be confused with** | [Scheduled traffic](#scheduled-traffic) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [AI group](#ai-group), [Traffic density](#traffic-density), [Time factor](#time-factor) |

Notes:

- The counts in the lists spec differ: 193 `unsched_trafficdens.txt` (2026-10-04) against 250 (2026-10-11, test) [C]. Not reconciled.
- A `[trafficdensity]` hour can be above 24 (`TH_Wald`: 25.000) [C]. OPTS wraps the hour modulo 24 [K] (`crates/opts-traffic-density/src/density.rs:31`).

---

### Water

| Field | Value |
| :--- | :--- |
| **Kind** | File, `tile_<x>_<y>.map.water` |
| **Domain** | Maps and traffic |
| **Definition** | A 20-byte binary file with the water level at the four corners of one tile. |
| **Spec** | [Map tiles](../../src/formats/map/tiles.md) (`.map.water`) |
| **Report** | [01](../reports/01-installation-inventory.md): 1,971 files (2026-11-27); [02](../reports/02-format-coverage.md): 1,485 (2026-10-04); tiles spec: 1,906 files in 40 maps, 2026-10-04 |
| **Code home** | `crates/opts-omsi-map/src/formats/map/water.rs` [K] |
| **Evidence** | [C] (size and corner levels, 2026-10-16); [K] |
| **Status** | 🟡 Draft. The version value `1` and the drawing rule are ❓ (Q-M07) |
| **Open** | Q-M07, Q-M08 (per-map `water.tga` and bump files) |
| **Aliases** | `.water` |
| **Not to be confused with** | [Terrain](#terrain) (the ground); the per-map water texture files, which are not referenced by name in any file [C] (tiles spec, 47 maps, 2026-10-18) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Tile](#tile), [Terrain](#terrain) |

Notes:

- The four values are the water levels at the tile's corners, and they are shared with the neighbours [C] (tiles spec, 1,906 files, 2026-10-16).
- The `[water]` marker in the tile tells whether water is drawn; 93 files lack it [C] (2026-10-16). Whether the marker is the switch is ❓ (Q-M07).

---

## Disagreements between spec, code and reports

One line each. These are for the owner and the spec and code owners. Nothing here was resolved by the glossary editor.

1. Tile size: `tiles.md` gives 300 m as the universal size, labelled "confirmed by Mutation Kit 2" with no test ID (❓, ISS-098). The same page measures 372 m and 382.8 m on flagged maps, and `global-cfg.md` plus `streaming-coordinates.md` say flagged maps use Web-Mercator tiles.
2. Scheduled AI: `ai-traffic.md` §8 lists scheduled AI as a later extension and says `Agent` needs a `route` field. Code has `Agent::route` and `stops` (`crates/opts-traffic/src/agent.rs:83,85`), `opts-world-load/src/traffic/scheduled/`, and a test. The design page is stale.
3. Dynamic mode: report 03 says "not built"; `ai-vehicle-config.md` says the dynamic mode is open; `opts-scripted-drive` is referenced from `opts-world-load`. Which of these is the live state is ❓.
4. Path types: `sco.md` and `sli.md` give types `0` to `2`. `lane-kinds.md` gives `0` to `3` (aircraft). The traffic lane kind enum has three kinds (`ids.rs:9`).
5. Stop-list keyword: report 03 says `sco.md` has `[busstop]` objects. The spec text names bus stops as an object category, with no `[busstop]` keyword. The keyword is in `Busstops.cfg` only.
6. Map count: `global-cfg.md` (2026-10-04) counts 46 `global.cfg` including the template; report 01 (2026-11-27) counts 47 map folders.
7. Tile count: spec 11,471 of 16,639 against report 04 14,459 of 16,523 (ISS-105, under re-count).
8. `.map` count: spec 15,118 (2026-11-29; 13,938 on 2026-10-04, not reproduced) against report 01 18,309 (2026-11-27). Not in ISS-107.
9. Timetable file counts: three sources, three numbers (see [Timetable](#timetable)). Not in ISS-107.
10. `.hof` count: 626 (report 01), 27,729 (report 02), 27,779 (hof spec). Not in ISS-107.
11. `.prt` count: 16,071 (report 01, explained by 16,060 tile files plus 11 other names) against 13,344 (report 02) and 16,060 (tiles spec, 2026-11-29). ISS-107 names the `.prt` pair; report 02's older figure is not reconciled.
12. `Q-M01` is used for two different questions: the tile size and origin (`tiles.md`), and the world-space axis signs (strategy §8.2). This file uses the tile-size meaning and marks the axis question as open.
13. Lists parser: the module doc of `crates/opts-omsi-map/src/formats/map/lists.rs:7` says the legacy syntax is read into its `groups`; the `opts-omsi-ailist` crate doc says that crate holds the legacy syntax. The design page's `formats/map/lists/legacy.rs` does not exist (checked 2026-12-14). Code documentation is inconsistent.
14. `ai-traffic.md` §2 and §7 place parsing in `opts-core`. The parsers are in `opts-omsi-*` (ISS-103).
15. `Course`: no spec defines it; report 03 calls the route code's second part a course; the code calls it a route number (`crates/opts-omsi-vehicles/src/formats/vehicles/hof.rs:74`).
16. Join tolerance: the lists of AI road traffic §3.1 give 0.25 m; the code default `position_tolerance` is 0.75 m (`crates/opts-traffic-lanes/src/graph/lane.rs:72`). Which one the join uses is ❓.
17. Conflict module: the design page names `opts_traffic::conflict`; the code is `crates/opts-traffic-lanes/src/conflict.rs`.

## Not covered in this pass

- Points (`[switch]`, `[switchdir]`) and rail signalling. They are placed map content, but not in the scope list for this file.
- Ground layers (`[groundtex]`) and the texture masks. The tile and manifest entries cite them.
- Pedestrian entries beyond the population lists.
- The `.zug` and articulation pages were only cited, not read in full (see [Consist](#consist)).
- Cross-domain links to the other three glossaries are written as names, not links, because those files are not merged yet. Terms that appear in other domains: Consist (also vehicles), Path and Hof (also vehicles), IDM (also engine and project, moved here by strategy §9.5).
