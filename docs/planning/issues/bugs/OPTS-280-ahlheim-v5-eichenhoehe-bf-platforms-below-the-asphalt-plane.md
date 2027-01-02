---
id: OPTS-280
type: bug
title: "Ahlheim V5 Eichenhöhe Bf: platforms below the asphalt plane"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0090
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-280: Ahlheim V5 Eichenhöhe Bf: platforms below the asphalt plane
## Observed behaviour

Investigated on 2026-10-19: the map data gives the platform splines (`gw_3m_*`, top +0.25 m) the same datum as the slab splines (`8m_Beton`, top +0.10 m), which means 15 cm kerbs. Using the authored terrain for objects changed nothing.

The defect is not reproduced yet. It waits for a screenshot or a position from the project lead.

## Expected behaviour

The platforms at the taxi and track side of the stop are not below the asphalt plane.

## Done when

- [ ] The defect is reproduced at the position the project lead gives.
- [ ] At that position the platforms are not below the asphalt plane.

## Research

Code trace of the height chain, rated causes, synthetic test and game checks: [iss276-280-282-ground-heights-2026-12-31](../../../dev/research/iss276-280-282-ground-heights-2026-12-31.md).

## Decision brief (2026-12-31)

The defect is not reproduced. The research note `docs/dev/research/iss276-280-282-ground-heights-2026-12-31.md` (section 3) ranks the causes: a chained `[spline_h]` (likely), the edge fit raising terrain beside the road (only possible), and the rest (not supported). Nothing settles which one without the position.

### Q1. Reproduce first, or act on a likely cause?

- **Options**
  - A. Wait for the project lead's position, then run the terrain and map probes at that point. Benefit: decides the cause. Cost: a reply. Risk: none.
  - B. Apply the OPTS-276 chain fix now. Benefit: may fix it. Cost: a global change without a reproduction. Risk: other maps move.
  - C. Raise the platforms by 0.15 m in the data. Cost: a content hack. Risk: hides the cause.
- **Recommendation: A.**
- **If the owner defers:** the ticket stays in backlog; nothing changes.
- **Owner provides:** the position of the platform on the taxi or track side, and a screenshot.

**Index hand-off:** Q1 (the position).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Wait for the position, then probe; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
