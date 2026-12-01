# ISS-101: Explain the dangling bump-map and scenery texture references

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-101 (knowledge hub strategy, 2026-11-27) |
| **Severity** | minor (visual; the affected meshes still load) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | partly done 2026-12-01 in `dfc7c169` (on `integration`, not yet on master). Implemented: a vehicle `[matl_bumpmap]` name goes through the same lookup as diffuse textures and binds as the normal map (`model/texture_load/bump.rs`); a dangling name falls back and is reported once; the material keeps no normal map when nothing resolves. Scenery references use the same chain (tests `texture_fallback_chain`, `texture_bump_map`). Open: the in-game bump-map look (the map is decoded as sRGB and the bump factor is ignored; not checked in game). Earlier: open, partly answered 2026-11-29 (research note written; runtime test open). |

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

## Status update 2026-11-29

Research: `docs/dev/research/iss101-bumpmap-2026-11-29.md` (scan scripts in the scratch folder named there).

- **Bump maps (Q-R02):** 6,067 dangling of 9,574 reproduced. 5,829 (96.1 %) are one cross-vehicle copy pattern: `sd80_bump.bmp` (5,725) and two other names, which exist in other vehicles' texture folders. No spec rule explains them. A missing bump map is a no-op in OPTS (parsed, never loaded). OMSI's behaviour is not known. Open: the runtime fixture in the research note, section 4.
- **Scenery `[matl]` (Q-R09):** 2,863 dangling of 29,961 (9.6 %), not 5,274. 630 are runtime text fields, 289 are `.bmp` to `.dds` (T204), 750 are other extension swaps, 265 sit in the pack tree, 611 are elsewhere in the install, 318 are absent. Report 04's 5,274 is not reproduced. Open.
- **Mesh (`[mesh]`, 8.2 %):** not re-counted here.

Done when:

- Group table and recount: in `docs/dev/research/iss101-bumpmap-2026-11-29.md`, with scan commands. Done.
- Q-R02 and Q-R09: stay open. Remaining: the runtime fixture (Q-R02, Q-R02b, Q-R09, Q-R09b) and the report 04 discrepancy (Q-R09c).
- `model_cfg.md` and `sco.md`: `sco.md` line 36 now carries the counted folder rule. `model_cfg.md` is unchanged: no rule is confirmed for bump maps.
- Report 04's Resolution statistics are not edited. The new note is not yet cited from `model_cfg.md`.
