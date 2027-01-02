---
id: OPTS-282
type: bug
title: "Köln and Ahlheim ground decals: hatch island 10 cm above the asphalt"
status: backlog
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-282: Köln and Ahlheim ground decals: hatch island 10 cm above the asphalt
## Observed behaviour

The hatch island `Diabasis_sli` of `Kr_M_Engeldorfer_Franken.o3d` stands 10 cm above the asphalt. The card says this is by design, and that a reference is needed.

## Expected behaviour

Not stated on the card. The reference decides whether the height is right.

## Done when

- [ ] A reference for the height of the hatch island is found and recorded.
- [ ] The owner decides whether the island stays as designed or is changed, and the decision is recorded.

## Research

Code trace of the height chain, rated causes, synthetic test and game checks: [iss276-280-282-ground-heights-2026-12-31](../../../dev/research/iss276-280-282-ground-heights-2026-12-31.md).

## Decision brief (2026-12-31)

The research note `docs/dev/research/iss276-280-282-ground-heights-2026-12-31.md` (section 4, read in this pass) says the 10 cm height depends on the terrain under the island. Its case analysis: the decal stands 10 cm above the asphalt if the terrain is at asphalt height, and on the asphalt if the terrain is 10 cm under it. The card's 10 cm points to the second case, which the carve does not reach. Not verified in game.

### Q1. Is the 10 cm height a defect, and what does the reference say?

- **Options**
  - A. Keep the island as designed (the card says so). Benefit: no change. Cost: a visible 10 cm step if the design was not meant. Risk: low.
  - B. Lower the island to the asphalt level through the object's data. Benefit: matches the asphalt. Cost: a content change. Risk: if the design intended the height, the change is wrong.
  - C. Change the placement rule for `on_surface` decals (`placement.rs:56-90`, cited, unverified). Benefit: fixes the cause for all such decals. Cost: affects other decals (the research flags the BUS text fix history). Risk: moderate, global.
- **Recommendation: find the reference first (the ticket's first box). Without it, A.** Do not change the placement rule (C) without a reference and a list of affected decals.
- **If the owner defers:** the step stays; the card's "by design" stands.
- **Owner provides:** a reference for the height (an editor reference or the project lead's check), and the decision A, B or C.

**Index hand-off:** Q1 (reference, then A or B).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Find the reference first; until then the island stays as designed; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
