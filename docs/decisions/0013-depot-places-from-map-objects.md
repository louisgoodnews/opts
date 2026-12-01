# 0013: Depot places come from placed map objects carrying the [depot] flag

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | coordinator, on the research recommendation (option 1) |
| **Scope** | M-0158 (depot wash and tanking), `crates/opts-sim/src/vehicle/depot.rs` |

## Context
The depot model takes its depot flag from the caller, because the map data has no depot place. The formats give no location for a depot: `.hof` is vehicle data, `[newtour]` and `[standarddepot]` name a depot without a place, and `[aigroup_depot]` links a group to a `.hof`. Placed objects in tile `.map` files do carry x, y and z. The `[depot]` flag exists in 54 `.sco` files but no parser reads it.

## Options
1. Read `[depot]` as a flag on placed objects, as `busstop` is read, and use those objects as depot places. Cheap, follows an existing path. Chosen.
2. A spatial zone kind read from the map. Needs a box source that the formats do not give. Rejected for now.
3. A new OPTS file written by the editor. Not OMSI-compatible. Fallback only.
4. A name match on the `.hof`. Links a vehicle to a depot file, not to a place. Rejected.

## Decision
Option 1. The parser reads `[depot]`, and placed objects with the flag become depot places. The caller-supplied flag stays as a test seam.

## Consequences
Before the flag is relied on, the installed OMSI corpus is scanned: the flag must sit on depot objects, not on tutorial or other objects (a sample of ten placed objects checked against the map). Whether OMSI lets a bus wash and tank at such an object is still unverified. The acceptance check in game stays open.

## Notes

### 2026-12-01: corpus check (M-0158, `agent/m0158-depot-places`)

Installed OMSI: `/home/louisgoodnews/nvme2n1/steamapps/common/OMSI 2` (no `OMSI_PATH` set). Scan script in the scratch folder, `m0158-corpus/scan.py`. Scope: the 71 `.sco` files under `Sceneryobjects` whose line starts with `[depot]`, and the `[object]` records of every `tile_*.map` under `maps`. The tile maps are UTF-16 with a BOM; the scan decodes them so.

- 71 placed `[object]` records reference a `[depot]` `.sco` (41 distinct files). 11 of them are `[onlyeditor]` (drawn as nothing); 60 draw a mesh.
- Sample of ten placements (`random.seed(7)` over the 71), judged by the friendly name and the flags only; no model was viewed and no in-game check was made:

| # | Map | Object (friendly name) | Flags | Verdict by name |
| ---: | :--- | :--- | :--- | :--- |
| 1 | Hohenkirchen - Herrenhof | BTH-Dummy (20x20m) | onlyeditor | not a depot: placeholder |
| 2 | Rheinhausen | Bus_Waschhalle | mesh | depot-like: wash hall |
| 3 | Hohenkirchen - Herrenhof | Bushalle | mesh | depot-like: bus hall |
| 4 | Neuendorf | Busbetriebsstelle | mesh | depot-like: bus operations point |
| 5 | DBC_Map | harr_homa_spau_W | mesh | unclear from the name |
| 6 | DBC_Map | roos_waba_mich_W | mesh | unclear from the name |
| 7 | Hohenkirchen - Herrenhof | BTH-Dummy (20x20m) | onlyeditor | not a depot: placeholder |
| 8 | Wien 1 2005 Linie 24A | Kreuz_Eishalle2_Kagran | mesh | not a depot: a crossing (`viewapp_kreuzungen`) |
| 9 | Oberstedt 2017 | Busbetriebsstelle | mesh | depot-like: bus operations point |
| 10 | Bad Huegelsdorf 2020 | Bushalle | mesh | depot-like: bus hall |

Result: 5 of 10 are depot-like by name, 3 are not depots (two placeholder dummies and one crossing), 2 are unclear. The `[depot]` flag is therefore not a clean signal on its own. Placed objects with the flag would become depot places, and the dummies and the crossing would be among them.

Consequence: the wiring (flag, marker, place test) lands with no caller in the game, so no gameplay changes. Before a depot place drives a wash or tank in game, one of these is needed: a filter that drops the placeholder and crossing objects (for example by the `.sco` path or the friendly name, with the list written down), or a per-object check in game. The in-game acceptance check (M-0158 acceptance 3) is still open. Whether OMSI lets a bus wash and tank at these objects is still unverified.
