---
id: OPTS-290
type: task
title: "Water: per-map water textures and the [water] marker rule"
status: in-progress
resolution: null
priority: critical
severity: null
milestone: M-0067
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-290: Water: per-map water textures and the [water] marker rule
## Description

Water: format semantics, parser and rendering (M-0067, R-02) is in progress. Water is drawn since 2026-10-16, and the depth tint is done (2026-10-18). Tests verified passing on `master` on 2026-12-31.

Open:

- the per-map water textures (47 maps by fixed name, Q-M08);
- the `[water]` marker rule and in-tile interpolation (Q-M07), which need an in-engine OMSI check.

## Done when

- [ ] The per-map water textures are decided and applied for the 47 maps (Q-M08).
- [ ] The `[water]` marker rule is decided (Q-M07) and checked in the engine against OMSI.
- [ ] In-tile interpolation is checked in the engine against OMSI.

## Decision brief (2026-12-31)

**Priority: critical.** Three open questions; two need an in-engine check against OMSI.

**Question 1 (Q-M07). Is a `.water` file without the `[water]` marker drawn?** The marker is the editor's switch, and 93 water files carry no marker (for example 23 of 109 on `Lemmental_Neuenbreid`); one marker has no file.
- *(a) Keep the current rule: draw water only for tiles with the marker.* Benefit: matches the editor's switch; no water the author turned off. Cost: 93 files may be wrongly dry if OMSI draws them. Risk: medium.
- *(b) Draw every `.water` file.* Benefit: covers the 93 files if OMSI draws them. Cost: shows water the editor switched off, if OMSI does not. Risk: medium.
- *(c) Decide by an in-engine check first.* Benefit: evidence. Cost: needs a person with OMSI. Risk: none while the status quo holds.
- **Recommendation: (a) now, and (c) as the check before any change.** Evidence: `docs/src/formats/map/tiles.md:205`; the rule is the current behaviour, `docs/src/formats/map/tiles.md:205` states "OPTS draws water only for tiles with the marker".

**Question 2 (Q-M07). Interpolation inside a tile: bilinear or two triangles?** Options: bilinear, or two triangles (the split depends on the diagonal). **Recommendation:** check in the engine against one OMSI screenshot on a shore tile before changing the current code. **Unverified** which the current code uses.

**Question 3 (Q-M08). Per-map `water.tga`, `water_bump.bmp`, `water_envmap.bmp` (47 maps, fixed names, never referenced).**
- *(a) Keep the plain tinted translucent water.* Benefit: no change; no OMSI asset use. Cost: the map's own look is not reproduced. Risk: none.
- *(b) Use the files by fixed name as colour, bump and reflection.* Benefit: closer to the map look. Cost: what OMSI does with them is unknown; an in-engine comparison is needed. Risk: the files are OMSI assets; they may be read from the user's installation but must not be copied into the repository (CLAUDE.md §8, ADR-0002).
- **Recommendation: (a) now; (b) only after an OMSI comparison, with no copies of the files in the repo.**

**Documentation defect found.** `Q-M08` appears twice in `docs/src/formats/map/tiles.md` (lines 275 and 277, the second is `.prt`/`.surf`). `docs/planning/issues/tasks/OPTS-098-*.md:83` already notes this. Renumber one of them; this is a docs task, not a decision.

**If the owner defers:** water stays drawn as a tinted translucent plane with the marker rule; the critical item stays open; no regression.

**What the owner provides:** a person with OMSI to take one screenshot of a marked and an unmarked water tile on the same map (e.g. `Lemmental_Neuenbreid`), and one of a shore tile; approval of the fixed-name asset read in Q3(b).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Draw water only on tiles with the marker; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Compare one shore tile with an OMSI screenshot before changing the code; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: Keep the plain tinted water, and copy no water files; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
