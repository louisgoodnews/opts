---
id: OPTS-151
type: bug
title: "The MAN SD200 creeps from rest in neutral and in drive with the pedal released"
status: blocked
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [513485ee]
labels: []
created: 2026-12-08
updated: 2027-01-02
---

# OPTS-151: The MAN SD200 creeps from rest in neutral and in drive with the pedal released

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | not assigned (triage); the creep question from M-0073 and M-0123 |
| **Status** | blocked: the script reading needs the OMSI installation; the before and after measurements and the owner look need a game run. |

## Problem

With the parking brake released and the throttle at zero, the bus moves from rest:

- in **drive**, from 0.02 to 0.66 m/s in 18 s, on flat ground (grade 0 % at the start), with the grade rising to +0.38 % uphill along the heading at the end;
- in **neutral**, from 0.06 to 0.68 m/s in 18 s, on the same spot.

A downhill slope was the first explanation. The measurements rule it out: the spot is flat, the bus climbs during the drive run, and in neutral a grade of about 1 % would be needed to overcome the modelled rolling resistance of about 0.09 m/s², while the ground index gives 0.0 % at the start.

## Evidence (2026-12-08, the game at Berlin-Spandau with the MAN SD200, control protocol)

- `terrain.height` (added on this branch, protocol 1.39): start position grade 0.0 %, height 33.30 m.
- The script variable `m_wheel` (the drive torque, N·m) is 520 to 865 N·m while the throttle variable `throttle` is 0.0, in drive and in neutral alike. It falls as the bus speeds up (835 to 620 N·m over 18 s in neutral).
- The script's gear selector `antrieb_getr_gangwahl` stays at 4.0 after the neutral request, so the request does not reach the script's gear logic.

## Where the code is

- `crates/opts-bevy/src/vehicle_script/drive.rs:23-44`: `script_outputs` turns `M_Wheel` into the wheel torque (1 N·m per unit, `M_WHEEL_UNIT`), and the brake forces.
- `crates/opts-sim/src/vehicle/step/forces.rs:14-25`: `compute_script_forces` applies that torque at standstill, clamped by the friction limit.
- `crates/opts-bevy/src/vehicle_script/drive/startup.rs:54-70`: the gear request becomes the trigger `automatic_d`, `automatic_n` or `automatic_r`; it runs only when the gear changes.
- OMSI data (read for the trigger names only): `Vehicles/MAN_SD200/Model/model_SD77.cfg:845-902` defines the gear lever triggers `automatic_D`, `automatic_2`, `automatic_R_mouse` and `automatic_r-frei`. It defines no `automatic_N`. So the neutral trigger that OPTS raises has nothing to act on for this bus.

## Story 6.1: find the neutral position of this lever

- [ ] Read the SD200's main script (`script\man_sd80_main.osc`, named by `MAN_SD77.bus`) for how the gear selector and `M_Wheel` react to a neutral or a released lever. Report the findings in prose with file and line references (ADR-0002, no script text in the repository). Verified by: a note in this issue.
- [ ] Decide how neutral reaches the scripted drive: a neutral trigger the vehicle has, or an OPTS-side cut of the scripted torque in neutral. Verified by: a decision in `docs/decisions/`.

## Decision (owner, 2026-12-08): no creep on flat ground

The owner's expectation, which this issue now follows:

- On flat ground with the throttle at zero, the bus must not move, in drive and in neutral. The creep is a defect.
- On a slope, rolling is expected. The driver holds the bus with the service brake or the stop brake (Haltestellenbremse). The bus must not roll away on a slope without the driver's action.

Decided by the owner (2026-12-08): the stop brake (Haltestellenbremse) releases only after the brake is released, as on the real bus. Applying the throttle alone does not release it.

## Story 6.2: the creep in drive

- [x] Decided: the creep at zero throttle in gear D is not intended. Flat ground: no movement. Slope: the bus moves only as physics allows and the driver holds it with the brake. Verified by: this decision, recorded 2026-12-08.
- [x] Cut the scripted drive torque at zero throttle, and keep the drivetrain's parking-brake hold under the script's brake at standstill. The stop brake is modelled by the existing parking brake (`VehicleInputs::parking_brake`); no separate stop-brake state exists yet, so the release rule of the Decision is the parking brake's rule. Regression tests in `crates/opts-sim/src/vehicle/tests/creep.rs`: three fail on the parent commit (flat ground in drive and neutral, parking brake against script torque); two slope tests pass (an unbraked bus rolls, a set parking brake holds). Full workspace gate green.
- [ ] Before and after game measurements with `vehicle.script_vars m_wheel` and `terrain.height` at the Berlin-Spandau SD200 start, and the owner's look at the bus on flat ground and on a slope.

## Done when

- Flat ground at zero throttle gives no movement in drive or neutral, a slope is held by the brake, the measurements above are repeated, the owner has looked, and the gates pass.

## Research (2026-12-24)

Desk note: [../research/iss151-2026-12-24.md](../../../dev/research/iss151-2026-12-24.md). The throttle gate (step.rs) and the parking-brake hold (forces.rs) are in the code. The script reading (Story 6.1) and the game measurements stay open.

## Decision brief (2026-12-31)

The owner decided on 2026-12-08: no creep on flat ground; on a slope the driver holds the bus with a brake. The code fix (`513485ee`, tests in `crates/opts-sim/src/vehicle/tests/creep.rs`, verified present) is in. Open: the neutral signal and the game measurements.

### Q1. How is neutral reached for the scripted drive?

- **Options**
  - A. Keep the OPTS-side cut of scripted torque at zero throttle (current fix). Benefit: works without knowing the script. Cost: the script's own gear logic still does not see neutral. Risk: a neutral-specific behaviour the script expects is missed.
  - B. Use a neutral trigger the vehicle has. The ticket says `model_SD77.cfg:845-902` defines no `automatic_N` (cited, **unverified here**), so B needs a different trigger or the script's logic. Cost: script reading. Risk: wrong trigger.
  - C. Both: A now, and read the main script (in own words, under ADR-0002 and CLAUDE.md §8) to confirm how the selector and torque react.
- **Recommendation: C.** A is already in place and tested; the reading confirms that it masks nothing.
- **If the owner defers:** A stays in place; the gear selector stays at 4 in neutral (observed 2026-12-08).

### Q2. Does the stop brake need its own state?

- The owner said the stop brake (Haltestellenbremse) releases only after the brake is released. The code uses the existing parking brake as the stop brake (`VehicleInputs::parking_brake`).
- **Options:** A. Reuse the parking brake (current; meets the decision). B. Model a separate stop brake state. Cost: new state, new tests. Risk: moderate.
- **Recommendation: A** until a separate stop brake is needed.

### Q3. Game measurements and the owner's look

- Needed: `vehicle.script_vars m_wheel` and `terrain.height` at the Berlin-Spandau SD200 start, before and after, on flat ground and on a slope (ticket Story 6.2, third box, still unchecked).
- **Owner provides:** the look on flat ground and on a slope; one game run.

**Index hand-off:** Q1 (keep the cut, read the script to confirm) and the game measurement.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Keep the present rule, and confirm it by reading the main script, reported in our own words; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: The parking brake serves as the stop brake; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Open on 2027-01-02, not decided. Recommendation: Measure in the game and have the owner look; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Swarm b08 (2027-01-02)

2027-01-02 swarm b08: blocked, the script reading needs the OMSI installation; the before and after measurements and the owner look need a game run. Checked on `origin/master`: the fix `513485ee` is there (Story 6.2, second box). Story 6.1 (reading `man_sd80_main.osc`, decision 0099 Q1) and the third box of Story 6.2 are open.
