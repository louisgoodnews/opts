# ISS-101: Explain the dangling bump-map and scenery texture references

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-101 (knowledge hub strategy, 2026-11-27) |
| **Severity** | minor (visual; the affected meshes still load) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | open, reported 2026-11-27; not started |

## Problem

Report 04 (`docs/knowledge/reports/04-reference-graph.md`, Resolution statistics) finds two groups of texture references that do not resolve under the bases the specs name.

- `[matl_bumpmap]` in vehicle `model.cfg` files: 6,067 of 9,574 names (63 %) are absent from the vehicle's texture folders. The largest group belongs to one vehicle family. No spec rule explains them (Q-R02, 🔴 High).
- `[matl]` textures on scenery objects: 5,274 of 29,961 (17.6 %) resolve under none of the three tested folders. The `.dds` fallback was not applied in that count, so some may resolve at run time (Q-R09, 🟡 Medium).

Scenery `[mesh]` also has 5,964 of 72,879 (8.2 %) dangling references. They are noted here because they share the same question: whether OMSI skips a missing name or fails the object.

## Goal

Each dangling group is either explained by a cited rule, or recorded as dangling for OMSI as well, with the count and the scan that made it.

## Next

1. Group the 6,067 bump-map names by vehicle family (folder) and by name. Record the table in a new report under `docs/knowledge/reports/`, with the scan command.
2. For the largest family, check its texture folders and its config folders by hand. Record what is there, in our own words, without copying names of asset content beyond the file name pattern.
3. Apply the texture fallback rule settled by ISS-100 to the 5,274 scenery `[matl]` names, and count again.
4. If OMSI's behaviour is needed, run a behavioural test (a vehicle with a missing bump map, observed in game; our own fixture).
5. Write the outcome into `model_cfg.md` (bump maps) and `sco.md` (scenery texture rule), each with its tag.

## Done when

- The group table for the bump maps and the recount for scenery `[matl]` are in a new report, each with its scan command.
- Q-R02 and Q-R09 are each either closed with the rule that explains them, or stay open with the remaining count.
- `model_cfg.md` and `sco.md` state the outcome with tags.
- Report 04's Resolution statistics are not edited; the new report is cited from `model_cfg.md`.
