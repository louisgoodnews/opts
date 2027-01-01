# 0041: The "texture not found" errors at the player's tile name texchange masters and an absent band texture, not missing files that OPTS should find

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-02 |
| **Decided by** | agent `agent/first-run-errors`, on the run log of 2026-12-02 and the install |
| **Scope** | `opts-bevy` texture loading (`model/texture_load.rs`); `opts-omsi-vehicles` `[matl_change]`; the mesh registry row MI-0016; OPTS-130 |

## Context
The run logged `texture not found` for `SD80_02_texchange.bmp`, `zielband2.bmp`, `zielband1.bmp`, `linienband1.bmp`, `linienband2.bmp` and `linienband3.bmp` at tile (2399, 11283), each after "searched 3 folders".

## Evidence
- **Search rule.** `texture_load.rs` searches the object's folders, then the install `Texture` folder and the install root (`search_dirs`). "3 folders" is one vehicle folder plus those two. This matches the documented rule in `repaints.md` (a vehicle searches its own `texture` folders and its model's).
- **`SD80_02_texchange.bmp`.** No file of that name exists anywhere in the install. It is a texchange **master** name. `Vehicles/MAN_SD200/Texture/chtex_SD.cfg` defines `[newtexchangemaster] SD80_02_texchange.bmp`, driven by the variable `vis_SD80_polster`, with entries `SD80_02.bmp` and `SD81-82_02.bmp`. The model `Vehicles/MAN_SD200/Model/model_SD80.cfg` names it in `[matl_change]`. OPTS does not read `chtex` or `newtexchangemaster` files (no code path matches them; `[matl_change]` is parsed in `opts-omsi-vehicles/src/formats/vehicles/model/parse/material.rs` and never resolved). The loader therefore looks for a file named after a master, finds none, and falls back to the material colour (the same outcome MI-0016 records as a content defect; that classification is wrong, the install does define the swap).
- **`linienband1..3`, `zielband1`.** The `[texchanges]` block points to `..\Anzeigen\Rollband_SD79\chtex_rollband.cfg`, which defines `linienband1.bmp` with 16 entries (`Rollband_Ln1_01.bmp` ...). The same mechanism as above: masters, not files.
- **`zielband2.bmp`.** Named in the model's last `[matl_change]` block. The referenced `chtex_rollband.cfg` does not define it, and the only files of that name are in other vehicles' texture folders (`Vehicles/MB_O305*/Texture`, `Vehicles/VanHool_*/Texture`), which the MAN SD80 does not search. The install does not provide this name for this model, so the error is correct for it.
- **Which vehicle.** The player drives a Golf 2 with no `.bus` file in this run, so the textures belong to an AI vehicle on the route. That vehicle was not traced; the mapping above is from the model config.

## Classification
- `SD80_02_texchange.bmp`, `linienband1..3`, `zielband1`: an **OPTS gap** (the install provides the swap through texchange masters; OPTS does not implement them). Tracked as OPTS-130.
- `zielband2.bmp`: **missing install content** for this model; the error is correct.

## Decision
1. The error stays as it is for now: the message is accurate for the lookup as implemented, and it does not affect the load. The masters need a fixed rule (which entry a variable value selects, and the default) that the docs do not record, so implementing them now would guess the semantics. Recorded as OPTS-130.
2. MI-0016's classification ("texture not in the install") is wrong for the texchange-master names and should be corrected by the owner of that registry; this decision does not edit it.
