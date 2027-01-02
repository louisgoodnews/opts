---
id: OPTS-306
type: bug
title: "Default bus camera is too close: the trailer is not fully visible"
status: backlog
resolution: null
priority: low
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

# OPTS-306: Default bus camera is too close: the trailer is not fully visible
## Observed behaviour

Found on 2026-12-09 by the owner: the default bus camera is too close, and the trailer is not fully in frame.

## Expected behaviour

The default view is pulled back where the map allows, so the full vehicle including the trailer is in frame.

## Done when

- [ ] On a map that allows it, the default view shows the full vehicle with the trailer.
- [ ] The result is checked in the game and recorded.

## Decision brief (2026-12-31)

**Number of open questions: 1.**

### Q1. How far should the default external view pull back, so the trailer is in frame?

- **A. Raise the fixed default.** Change `EXTERNAL_DEFAULT_ZOOM_M` from 14 m to a value chosen in the game. Benefit: one constant, small change. Cost: one tuning pass. Risk: too far for short vehicles.
- **B. Fit the default to the vehicle's measured length (the whole consist) when it spawns.** Benefit: the whole vehicle is in frame for every vehicle. Cost: the consist length must be available to the camera. Risk: a bounding box that is wrong for some vehicles.
- **C. Keep 14 m and document the trailer as clipped.** Benefit: no change. Cost: the ticket's expected behaviour is not met.

**Evidence.**
- `crates/opts-bevy/src/camera/mode/vehicle_views.rs:30-32`: `EXTERNAL_DEFAULT_ZOOM_M = 14.0`, documented as "far enough to see the whole rear of a 12 m bus". The doc comment itself assumes a solo bus.
- `crates/opts-bevy/src/camera/reset.rs:54` and `crates/opts-bevy/src/camera/state.rs:145`: the reset returns `external_zoom` to `external_home_zoom`, which is set from that constant.
- The trailer's length and the map limit mentioned in the ticket are not verified here.

**Recommendation: B**, or A as a quick first step if the consist length is not yet available to the camera. If the owner defers, the default stays clipped for articulated vehicles.

**Owner needs:** the NLC 21 consist length in the game; one run on a map where the pull-back is allowed, to confirm the chosen value; a choice between A and B.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Fit the view to the length of the whole consist at spawn; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
