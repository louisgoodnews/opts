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
