---
id: ISS-280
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
updated: 2026-12-31
---

# ISS-280: Ahlheim V5 Eichenhöhe Bf: platforms below the asphalt plane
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
