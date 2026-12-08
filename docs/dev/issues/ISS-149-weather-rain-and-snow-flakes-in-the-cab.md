# ISS-149: Rain shows inside the bus, the snow setting seems to do nothing, and falling snow reads as rain

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | not assigned (triage) |
| **Status** | open, 2026-12-08; the cab rain is not yet reproduced |

## Problem

Three reports from the project lead on 2026-12-08:

1. Rain appears inside the bus. Not reproduced yet: the capture that was taken was from an external view, where the rain is correct. The cab view has not been captured.
2. The snow setting seemed to do nothing when tried under *Best Weather*. That is expected from the code: the snow setting only scales a snow preset, and *Best Weather* has no snow. The preset *Winter Snowfall* sets snow. This needs a clear rule for the player, or a message, not a fix.
3. Falling snow looks like rain streaks in the capture from *Starker Schneefall*. The flakes are small and fast, and the streaks come from the rain-style drop material.

## Where the code is

- `crates/opts-bevy/src/weather/catalogue/presets.rs:20-45`: the presets; *Rainy Afternoon* sets rain, *Winter Snowfall* sets snow.
- `crates/opts-bevy/src/weather/effects.rs:58-71`: the snow and rain factors that scale each preset.
- `crates/opts-bevy/src/view_scope.rs:56-80`: meshes scoped to the outside are hidden when the camera is inside the cab. Check whether the falling-particle meshes or the window rain overlays (`overlays.rs`, *Rain_Window*) use this scope.

## Story 4.1: reproduce the cab rain

- [ ] Capture the cab view in rain and in snow, and note the weather preset and the settings. Verified by: the captures and the `sim.get` output.
- [ ] Decide whether the flakes need their own material. Verified by: a decision in `docs/decisions/`.

## Done when

- The cab view is clear of precipitation, or the owner accepts the behaviour, the snow setting is explained to the player, and the owner has looked, and the gates pass.
