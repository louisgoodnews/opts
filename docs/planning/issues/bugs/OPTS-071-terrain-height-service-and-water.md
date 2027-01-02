---
id: OPTS-071
type: bug
title: "One height service, normal stitching, water waves and the Rheinhausen floating object"
status: blocked
resolution: null
priority: high
severity: major
milestone: M-0025
epic: null
blocked_by: []
relates_to: []
commits: [0c31321d, 1336008b, d5b24fbf]
labels: []
created: 2026-11-26
updated: 2027-01-02
---

# OPTS-071: One height service, normal stitching, water waves and the Rheinhausen floating object

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-071 (Phase 4 status audit, 2026-11-26) |
| **Severity** | major (player; floating objects are visible) |
| **Milestone** | [M-0025](../../../src/roadmap/phase-4/M-0025.md) Terrain Heightmap and Water Surface |
| **Status** | blocked: the seam screenshot and the Rheinhausen reproduction need a game run. |

## Problem

The terrain mesh, carve, layered ground and water with depth tint work. Four things stay open:

1. The game has two height sources. `GroundElevationQuery` (`opts-bevy`) is tested but no game code
   uses it; the game samples its own `GroundIndex`. Vehicle wheel heights and the segment pitch of
   the articulation (M-0053) need one service.
2. Normal stitching between terrain tiles is not done.
3. Wave displacement on the water surface is not done (the water has a depth tint only).
4. A floating object at Rheinhausen (spline-attached repeaters, audit F-004, F-007, F-008) is not
   fixed, and no OMSI check has been recorded.

## Evidence

- `crates/opts-bevy/src/terrain_query.rs` and `crates/opts-bevy/tests/terrain_query.rs` are the only
  users of `GroundElevationQuery` (grep, 2026-11-26).
- 9 files under `crates/opts-game/src` still use `GroundIndex`.
- `docs/src/roadmap/phase-4/M-0025.md:7`: "open: normal stitching, wave displacement, one height
  service"; M-0025 line 52: "the game still uses its own `GroundIndex`".
- `crates/opts-bevy/src/water.rs`: no wave displacement (M-0025 line 51).

## Next

1. Route the game's wheel-height and ground queries through one service (either move `GroundIndex`
   behind `GroundElevationQuery` or the reverse), and remove the temporary sampler named in M-0053.
2. Stitch normals at tile borders and check it at a border in the game.
3. Add wave displacement, or record that the water stays flat by decision.
4. Reproduce the Rheinhausen floating object with the map and a screenshot; fix or close it.

## Done when

- The game and the articulation use the same height service, and a test shows the same height
  from both paths before the change is removed.
- A tile border shows no normal seam in a recorded screenshot.
- The Rheinhausen object is fixed or closed with evidence in M-0025.

## Research (2026-12-23)

Desk research note: [OPTS-070 and OPTS-071: height service, normals, water, tile streaming threads (2026-12-23)](../../../dev/research/iss070-071-terrain-streaming-2026-12-23.md).

- Answered: the game already reads its heights through `GroundIndex`, which holds a `GroundElevationQuery` (§2.1). The two-source claim is stale. Proposed single service: `GroundIndex::height_at`; the per-tile terrain clone remains (§2.3).
- Answered: normals are stitched at tile borders (`border_normals.rs:41-57`); the transient seam depends on build order, the final state does not (§3.3). Visibility is still unseen.
- Answered: waves exist (`water/waves.rs`, since `d5b24fbf`). Vertex displacement at a 5 to 6.5 m grid is under-sampled; proposed: fragment-shader waves, or flat by decision (§4.3). Owner decides.
- Open: the Rheinhausen object is not reproduced; the entry point "Juliansberg" and a camera position are needed (§5.3). A possible cause (absolute-height crossings) is an inference, not verified.

## Decision brief (2026-12-31)

### Q1. Which height service becomes the single source?

- **Options**
  - A. `GroundIndex` becomes the service (add `height_at`; it already holds a `GroundElevationQuery`). Benefit: the game uses it in 9 files already; small change. Cost: the per-tile terrain clone stays. Risk: low.
  - B. `GroundElevationQuery` in `opts-bevy` becomes the service and the game moves to it. Benefit: the tested service is the one used. Cost: a larger change across 9 files. Risk: medium.
  - C. Keep both and add a parity test that both return the same height. Benefit: cheapest. Cost: two sources stay. Risk: drift.
- **Evidence:** `crates/opts-bevy/src/terrain_query.rs` is the only user of `GroundElevationQuery` (grep 2026-11-26 per ticket). Verified 2026-12-31: the file exists. Research note `docs/dev/research/iss070-071-terrain-streaming-2026-12-23.md` (289 lines, **not read in this pass**) sets out §2.1 and §2.3.
- **Recommendation: A, plus the parity test from C before the change is removed.**
- **If the owner defers:** the vehicle articulation keeps its own sampler (M-0053); the two paths can disagree.

### Q2. Water waves: fragment-shader waves, or flat by decision?

- **Options**
  - A. Fragment-shader waves (research §4.3). Benefit: visible waves at any grid. Cost: shader work and a review. Risk: performance on low-end GPUs.
  - B. Record the water as flat by decision. Benefit: no cost; the depth tint stays. Cost: a visible gap against the vehicle-sim goals. Risk: low.
  - C. Vertex waves on a finer grid. Cost: vertex count rises. Risk: under-sampling stays a problem.
- **Recommendation: B now, with A as the next step if a screenshot shows the flat water as a defect.** Vertex displacement on the current grid is under-sampled (ticket line 70), so C is not recommended.
- **Owner provides:** a decision (A or B).

### Q3. Rheinhausen floating object and the seam screenshot

- The object is not reproduced. Needed: the entry point "Juliansberg" and a camera position (research §5.3).
- **Owner provides:** the camera position and one screenshot; one screenshot of a tile border for the normal seam.
- **Options:** (A) wait for the reproduction (recommended); (B) close as not reproducible after a fixed period. Cost of B: a real defect may stay unrecorded.

**Index hand-off:** Q1 (service A) and Q2 (water B for now); Q3 waits on the owner.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: `GroundIndex` becomes the height service, after a parity test of both paths; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Water is flat by decision for now; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: The Rheinhausen item waits for a reproduction; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Close-out (2027-01-02)

2027-01-02 swarm b02: blocked, a recorded screenshot of a tile border and a reproduction of the Rheinhausen object need a game run with the OMSI content. The parity test of both height paths before `GroundIndex` becomes the one service (decision 0099, Q1) is code work that is still open.
