---
id: OPTS-194
type: task
title: "Tempomat: hold the current speed on `t`"
status: done
resolution: completed
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [a63a5730c]
labels: []
created: 2026-12-21
updated: 2026-12-29
---

# OPTS-194: Tempomat: hold the current speed on `t`

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | none assigned (owner intake, 2026-12-21) |
| **Status** | done (`a63a5730c`, 2026-12-29): `opts_sim::tempomat::Tempomat`, `K` action binding in `opts-bevy::action_keys::catalog`, `VehicleController` / `vehicle_input_system` wiring, Help table + EN/DE strings, and headless tests complete per decision 0086; open follow-ups: HUD indication, saving, and OMSI `keyboard.cfg` check. |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Area** | `opts-bevy` vehicle input and simulation; key bindings in `control/keys` |

## Summary

Owner story (2026-12-21): "On `t` press the bus should hold the current velocity automatically."

When the player presses `t` while driving, the bus holds the speed it has at that moment without the driver using the throttle.

## Open questions for the owner

1. Which speed range engages it, and what happens below it (for example, below 5 km/h it does not engage)?
2. What cancels it: the brake, the throttle, a second `t`, or all three?
3. On a slope, may the bus brake to hold the speed downhill, or only add throttle?
4. Is there a HUD indication, and is the state saved with the settings?
5. The `t` key appears in the key lists (`crates/opts-bevy/src/control/keys/tables.rs`, `vehicle_triggers/bindings/rows.rs`), not as a bound action. Confirm it is free in the key registry before binding.

## Draft acceptance (for the owner to confirm)

- On level road, pressing `t` at a speed inside the range holds that speed within 0.5 km/h after 10 s of simulated time.
- The brake pedal or the throttle cancels it; a second `t` cancels it.
- A test covers engage, hold, brake cancel and `t` cancel in the headless simulation.
- No file over 150 code lines and no function over 80 (`scripts/structure_audit.py check`).

## Research (2026-12-23)

Desk research note: [Driver assists research](../../../dev/research/iss194-195-driver-assists-2026-12-23.md).

- Answered: `t` is **not** free. It is the default of the `ticket` action (`crates/opts-game/src/vehicle_keys/table.rs:118`), and OMSI's ticket trigger still fires on it because `T` is not reserved (note section 2.1).
- Answered (proposed only): the hold would act on the pedal values in `crates/opts-bevy/src/vehicle_sim/input.rs:85-108`. Scripted and built-in drive both read those values (note section 4).
- Proposed, owner to decide: engage from 20 km/h; service brake, second `t` and gear to neutral cancel; throttle overrides (note section 3.1 to 3.4).
- Still open for the owner: the speed range and cancel rules of real city buses and coaches. No public source was retrieved (note section 3).
- Still open, needs the OMSI install: whether `keyboard.cfg` binds a cruise trigger or another key in the free set A, C, I, J, K, O, U, V, Y (note section 3.5).

## Research (2026-12-24)

Desk research note: [tempomat key and cancel questions](../../../dev/research/iss194-2026-12-24.md). `t` is the default of the `ticket` action, so it is not free, and no hold-speed code exists in the vehicle input.
