# ISS-148: Snow on splines, roads and trees appears and disappears with the camera distance

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | not assigned (triage) |
| **Status** | open, 2026-12-08 |

## Problem

Under the *Starker Schneefall* (heavy snowfall) weather, the snow cover on the spline roads and footpaths, and the snow on trees and other scenery, appears when the camera comes close and disappears when it moves away, or the other way round. The snow on trees comes and goes in the same way.

Observed 2026-12-08 on Berlin-Spandau with the camera in the cockpit and external views (two captures: a close view of a side road with snowy trees and a far view of a wide street).

## Where the code is

Starting points, not yet traced:

- `crates/opts-bevy/src/weather/effects.rs`: snow cover (`snow_percent`, `snow_factor`) and the wet and snowy ground setting.
- `crates/opts-bevy/src/ground_material.rs`: the ground material that takes the snow cover.
- `crates/opts-bevy/src/scenery_runtime/effects.rs`: scenery effects of the weather.
- `crates/opts-bevy/src/model/texture_load/texchange.rs`: texture changes of the snow state on models.

## Story 3.1: find the distance rule

- [ ] Trace how the snow state reaches roads, footpaths and scenery models, and where a distance or a level-of-detail choice can switch it. Verified by: a list with file and line.
- [ ] Record the snow state at three camera distances with the same weather and time. Verified by: three captures with their `sim.get` output.

## Done when

- The snow cover does not change with the camera distance, or the change is a documented rule, and the owner has looked, and the gates pass.
