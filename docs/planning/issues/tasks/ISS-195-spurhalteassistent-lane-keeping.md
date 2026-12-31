---
id: ISS-195
type: task
title: "Spurhalteassistent (lane-keeping assist)"
status: in-progress
resolution: null
priority: low
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-21
updated: 2026-12-30
---

# ISS-195: Spurhalteassistent (lane-keeping assist)

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | none assigned (owner intake, 2026-12-21) |
| **Status** | in progress: pure hint-only logic (`opts_sim::lane_assist::LaneAssist`, `LaneHint`), `threshold_from_lane_width` (from `[path]` field 4 width in `sli.md:195`), `I` action binding in `opts-bevy::action_keys::catalog`, `VehicleController` / `vehicle_input_system` wiring, Help table + EN/DE strings, and unit tests (`3/3` passing) implemented per [decision 0087](../../../decisions/0087-iss195-lane-hint-centre-line-player-only.md); open: corpus check of `[path]` width, HUD display, and in-game check. |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Area** | `opts-bevy` vehicle input and steering; road data in the map loader |

## Summary

Owner story (2026-12-21): "spurhalteassistent" (lane-keeping assistant). The bus steers to keep itself inside its lane while the assist is on.

## Decisions (2026-12-27, [decision 0087](../../../decisions/0087-iss195-lane-hint-centre-line-player-only.md))

1. **Lane centre:** the `[path]` spline centre line offset by `offset_x` (`crates/opts-traffic/src/source/segments.rs:40`).
1a. **Lane width:** `[path]` field 4 carries a width (`sli.md:195`, `sco.md:439`); `LaneAssist::threshold_from_lane_width` derives the lateral clearance threshold, while a corpus check confirming whether field 4 is the full lane width remains open.
2. **Activation & speed:** default off, toggled by `I`, active at `>= 20 km/h` (`MIN_SPEED_KMH`).
3. **Override / steering:** hint only — never injects or overrides steering, so no driver takeover is needed.
4. **Effect:** drift hint (`Off`, `BelowMinSpeed`, `Centered`, `DriftLeft`, `DriftRight`), no lane-holding torque.
5. **Scope:** player's bus only.

## Acceptance

- [x] Default off; toggles on `I`; returns `BelowMinSpeed` below `20 km/h` (`lane_assist::tests::defaults_off_and_gates_on_min_speed`).
- [x] Reports `Centered`, `DriftLeft`, or `DriftRight` without altering steering (`lane_assist::tests::reports_centered_or_drift_side_without_steering`).
- [x] Computes half-clearance threshold from `[path]` lane width and vehicle width (`lane_assist::tests::threshold_from_lane_width_computes_half_clearance`).
- [ ] Corpus check confirming whether `[path]` field 4 is the full lane width (needs an OMSI install).
- [ ] HUD indicator showing the active `LaneHint` while driving.

## Research (2026-12-23)

Desk research note: [Driver assists research](../../../dev/research/iss194-195-driver-assists-2026-12-23.md).

- Answered: a width **does** exist. A `[path]` record carries it (`sli.md:195`, `sco.md:439`; parsed at `crates/opts-omsi-scenery/src/formats/scenery/sli/parse/profile.rs:57`). It is copied into the lane graph but never read there (note section 2.2).
- Answered: the lane centre is the spline centre line offset by `offset_x` (`crates/opts-traffic/src/source/segments.rs:40`) (note section 2.3).
- Answered from public sources: German lanes are 2.75 m to 3.75 m wide; bus width limit 2.55 m (secondary sources; RASt 06 and StVZO § 32 text not read) (note section 5).
- Answered: AI traffic does not measure lateral offset; it sits on the centre line (note section 6.1). The player matcher picks a lane by distance, heading and course bonus (note section 6.2).
- Still open for the owner: activation speed and steering override. R79 and R130 texts could not be read here (note section 5.3).
- Still open, needs an OMSI install or a corpus check: whether the `[path]` width is the full lane width (note section 2.2).

## Research (2026-12-24)

Desk research note: [lane-keeping code and open questions](../../../dev/research/iss195-2026-12-24.md). The `[path]` width is parsed and copied into lanes but traffic does not read it; no lane-keeping code exists.
