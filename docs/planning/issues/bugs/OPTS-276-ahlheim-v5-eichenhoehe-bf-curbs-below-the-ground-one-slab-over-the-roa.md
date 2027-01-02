---
id: OPTS-276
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
updated: 2027-01-02
---

# OPTS-276: Ahlheim V5 Eichenhöhe Bf: curbs below the ground; one slab over the road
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

## Decision brief (2026-12-31)

The ticket is in backlog. The research note `docs/dev/research/iss276-280-282-ground-heights-2026-12-31.md` rates the causes (its section 2, read in this pass). No test has been written and no map data was opened.

### Q1. Fix the chained `[spline_h]` end height now, or reproduce first?

- **Options**
  - A. Fix the chained end height in `spline_end_pose` (research cites `crates/opts-omsi-map/src/formats/map/tile/spline.rs:106`; **unverified here**): use the spline's own height at its end, not the linear value. Benefit: one line; the research says it explains both symptoms if the chain is right. Cost: it changes every chained `[spline_h]` in every map. Risk: other maps with correct chains could move.
  - B. Apply a data-specific correction for the Eichenhöhe stop. Benefit: no global change. Cost: a content workaround, not a fix. Risk: low, but it hides the cause.
  - C. Reproduce first: use the project lead's position, the map probe on the Eichenhöhe tile, and the terrain probe (see the research note). Cost: one lead reply and one probe run. Risk: none.
- **Recommendation: C, then A with a map-wide probe.** A global change needs the evidence that the chain is the cause, and a check that other maps do not move.
- **If the owner defers:** the defect stays; the viaduct slab keeps covering the road.
- **Owner provides:** the project lead's screenshots or position; permission to run the map probe on the installed Eichenhöhe map data (a read of map data, not binaries).

### Q2. Should the synthetic test be added before the fix?

- The research gives a test that fails today (`tile/tests/splines.rs`, a `[spline_h]` with rise 4.0 followed by a chained `[spline]`; expected z 9.0, today 5.0). It was derived by reading, not run.
- **Recommendation:** yes. Write and run it first, so the failure is recorded (BOARD DoD 10).
- **Owner provides:** nothing; this is agent work once Q1 is approved.

**Index hand-off:** Q1 (reproduce first; the lead's position is the blocker).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Reproduce first, then fix with a probe over the whole map; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Yes, and record its failure; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
