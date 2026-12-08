# ISS-151: The MAN SD200 creeps from rest in neutral and in drive with the pedal released

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | not assigned (triage); the creep question from M-0073 and M-0123 |
| **Status** | open, 2026-12-08; cause located in the scripted drive, fix not decided |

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

## Story 6.2: the creep in drive

- [ ] Decide whether the creep at idle in gear D is the intended automatic (torque converter) behaviour of the script, and at what speed it should stop. Verified by: a decision and a before and after measurement with `vehicle.script_vars m_wheel` and `terrain.height`.

## Done when

- Neutral gives no drive torque, drive creeps only as the decision in Story 6.2 says, the measurements above are repeated, and the owner has looked, and the gates pass.
