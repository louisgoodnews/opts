---
id: OPTS-101
type: task
title: "Explain the dangling bump-map and scenery texture references"
status: done
resolution: completed
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [dfc7c169, defb3a98]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-101: Explain the dangling bump-map and scenery texture references

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-101 (knowledge hub strategy, 2026-11-27) |
| **Severity** | minor (visual; the affected meshes still load) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | done: groups and recount in report 07, outcome stated in `model_cfg.md` and `sco.md` (`defb3a98`); Q-R02 and Q-R09 stay open, need a game run |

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
3. Apply the texture fallback rule settled by OPTS-100 to the 5,274 scenery `[matl]` names, and count again.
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

## Decision brief (2026-12-31)

### Q1. What do the 6,067 dangling bump-map names mean for OMSI?

96.1 % (5,829) are one cross-vehicle copy pattern: `sd80_bump.bmp` and two other names, which exist in other vehicles' texture folders (status update 2026-11-29; `docs/dev/research/iss101-bumpmap-2026-11-29.md`). No spec rule explains them. In OPTS a missing bump map is parsed and never loaded, so it is a no-op (ticket status; not re-checked here).

Options:
- (a) Record them as dangling for OMSI too, with the count and the scan. Benefit: true and cheap. Cost: OMSI's own behaviour stays unknown. Risk: a visual gap on some vehicles.
- (b) Find a fallback rule (cross-vehicle copy) and add it. Benefit: matches a pattern. Cost: no spec rule yet, so a guess. Risk: wrong copies.
- (c) Run the runtime fixture (Q-R02 and Q-R02b) first. Benefit: observed. Cost: a game run.

Recommendation: (a) now, and (c) if the look matters. Owner provides: a game run for (c), and a look at one vehicle with a missing bump map.

### Q2. Which scenery `[matl]` count is correct: 2,863 or 5,274?

The recount gives 2,863 of 29,961 (9.6 %), and report 04's 5,274 is not reproduced (status update). Options: (a) cite 2,863 with the scan, and mark report 04's figure as a discrepancy (Q-R09c); (b) re-run report 04. Recommendation: (a), since the report's body is frozen (ticket line 54).

Owner provides: the choice.

### Q3. Does OMSI skip a missing name, or fail the object?

Open (ticket Next 4). The same question covers scenery `[mesh]` (8.2 %, 5,964 of 72,879). Needs a game run with a fixture. Owner provides: the run.

If the owner defers: the dangling groups are recorded with counts only, and `model_cfg.md` stays without a rule for bump maps (as the status says).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Record the 6,067 names as dangling, with count and scan; OMSI's behaviour stays ❓; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Decision 2027-01-02: Cite 2,863 with its scan and mark 5,274 as a discrepancy; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q3.** Open on 2027-01-02, not decided. Recommendation: Test a missing name with a fixture; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Completion (2027-01-02)

2027-01-02 swarm b04: done.

- [x] Bump-map groups and the scenery recount, with the scan commands: [report 07](../../../knowledge/reports/07-texture-dangling.md) (`defb3a98`).
- [x] Q-R02 stays open (6,067 remaining) and Q-R09 stays open (2,863 remaining).
- [x] `model_cfg.md` (`[matl_bumpmap]`) and `sco.md` (texture row) state the outcome with tags.
- [x] Report 04 is not edited; `model_cfg.md` cites report 07.
