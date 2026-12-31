---
id: ISS-276
type: bug
title: "Ahlheim V5 Eichenhöhe Bf: curbs below the ground; one slab over the road"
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

# ISS-276: Ahlheim V5 Eichenhöhe Bf: curbs below the ground; one slab over the road
## Observed behaviour

Reported by the project lead on 2026-10-19 with screenshots: a dark slab covers the road below the viaduct, and the stop's curbs sink under the terrain.

## Expected behaviour

The curbs stand on the ground, and no slab covers the road below the viaduct.

## Done when

- [ ] The curbs of the Eichenhöhe Bf stop are not below the ground in the game.
- [ ] The road below the viaduct is not covered by the dark slab.
- [ ] The result is checked against the project lead's screenshots, and the check is recorded in the issue.

## Research

Code trace of the height chain, rated causes, synthetic test and game checks: [iss276-280-282-ground-heights-2026-12-31](../../../dev/research/iss276-280-282-ground-heights-2026-12-31.md).
