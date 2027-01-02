---
id: OPTS-195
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
updated: 2027-01-02
---

# OPTS-195: Spurhalteassistent (lane-keeping assist)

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

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket, decision 0087 and the desk notes. The activation speed, the steering rule and the centre-line target are decided (0087). What is open is the width check, the HUD and the in-game check.

**Stale premise.** The 2026-12-24 desk note says "no lane-keeping code exists". That is out of date: `LaneAssist` exists at `crates/opts-sim/src/lane_assist.rs` with `MIN_SPEED_KMH = 20.0` at line 11 (verified), and it is wired into the vehicle controller at `crates/opts-bevy/src/vehicle_sim/controller.rs` (verified). The ticket's three unit tests are in that file (`lane_assist.rs:94`, `:109`, `:120`, verified).

**Width evidence.** The `[path]` width is parsed (`crates/opts-omsi-scenery/src/formats/scenery/sli/parse/profile.rs:57`, per the note) and copied into traffic segments (`crates/opts-traffic/src/source/segments.rs:45`, per the note; the centre-line offset is at `segments.rs:40`, verified). The docs do not say whether the field is the full lane width (`docs/src/formats/text/sli.md:195`, per the note).

### Question 1. Is the `[path]` width the full lane width?

- **(A) Assume it is, and use it for the clearance threshold** (current code path). Benefit: no extra check. Cost: none now. Risk: the threshold is wrong if the field means something else; the assist reports drift too early or too late.
- **(B) Check a corpus of installed scenery files** (read the field and compare with published German lane widths of 2.75 to 3.75 m, from secondary sources only). Benefit: the threshold is based on data. Cost: an OMSI installation; the check must record numbers and never copy script or scenery text (CLAUDE.md §8). Risk: none.
- **(C) Use a fixed default lane width** for the clearance and ignore the field. Benefit: independent of the field. Cost: less accurate on wide or narrow lanes. Risk: low.

**Recommendation: (B), and until it is done, (C) as the fallback** (the lane graph uses a 2.5 m default when no width is given, per the note, `crates/opts-traffic-lanes/src/graph/segment.rs:45`, not verified by me). **If the owner defers:** the hint works with the fixed fallback; the acceptance checkbox stays open.

**Owner provides:** the OMSI installation for the corpus check, or a decision to accept (C).

### Question 2. HUD indicator

The acceptance needs a HUD that shows the active `LaneHint`. **Options:** (A) a small text or icon in the existing HUD; (B) a tone only. **Recommendation:** (A), with a localisation key for each state. **Owner provides:** the look.

### Question 3. In-game check

The ticket's "in-game check" needs a driving session on the owner's machine with the assist on. **Owner provides:** that session and the result.

**Evidence gaps.** Public lane widths and the R79 and R130 texts were not read by me (desk note §5).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Check a set of installed scenery files; 2.5 m stays the fallback; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: A small text or icon in the existing HUD, with a localisation key per state; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Open on 2027-01-02, not decided. Recommendation: Check the hint in the game; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
