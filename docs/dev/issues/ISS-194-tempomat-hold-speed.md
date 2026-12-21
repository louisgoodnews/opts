# ISS-194: Tempomat: hold the current speed on `t`

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | none assigned (owner intake, 2026-12-21) |
| **Status** | open, intake. Not Ready: no milestone (Ready rule 1), and the acceptance below is a draft the owner has not confirmed (rule 2). |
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
