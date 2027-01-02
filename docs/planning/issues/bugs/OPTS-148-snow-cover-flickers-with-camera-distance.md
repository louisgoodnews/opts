---
id: OPTS-148
type: bug
title: "Snow on splines, roads and trees appears and disappears with the camera distance"
status: blocked
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [f28d5441]
labels: []
created: 2026-12-08
updated: 2027-01-02
---

# OPTS-148: Snow on splines, roads and trees appears and disappears with the camera distance

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | not assigned (triage) |
| **Status** | blocked: the three-distance captures (Story 3.1) need a game run; no fix before them |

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

## Trace 2026-12-10 (code only)

Read-only trace of the code (no build, no run, no capture). Line numbers are for the worktree
`agent/iss148-snow-trace` at the time of the trace. "Distance" means a rule that depends on the
camera's distance to the object.

### Snow state: source and ground/road path (no distance term)

| # | File:line | What it does | Distance? |
| :-- | :--- | :--- | :--- |
| 1 | `crates/opts-bevy/src/weather/catalogue/presets.rs:32-37` | The *Winter Snowfall* preset sets `precip.kind = Snow`, `w.snow = true`, `w.snow_on_road = true`. | no |
| 2 | `crates/opts-bevy/src/weather/conditions.rs:67-70` | `WeatherConditions.snow` (ground) and `snow_on_road` (roads). | no |
| 3 | `crates/opts-world-load/src/ai_weather.rs:15-25` | `wanted_state(env, effects)`: returns `SurfaceState::default()` (dry) when `effects.wet_ground` is off, else `surface_state_for(conditions, rain_factor, snow_factor)`. Re-exported at `crates/opts-game/src/in_game/weather/surfaces.rs:28`. | no |
| 4 | `crates/opts-bevy/src/weather/effects.rs:58-62` | `snow_factor()` = `graphics.snow_intensity` / 100 (the setting, not the camera). | no |
| 5 | `crates/opts-bevy/src/weather/effects/surface.rs:29-46` | `surface_state_for`: `snow_ground = 0.85 * snow` if `c.snow`; `snow_road = 0.7 * snow` if `c.snow_on_road`; also sets wetness and puddles. | no |
| 6 | `crates/opts-bevy/src/weather/effects/surface.rs:51-59` | `road_surface`: tints the road base colour towards `[0.92, 0.94, 0.97]` by `snow_road`, and lowers roughness with wetness. | no |
| 7 | `crates/opts-game/src/in_game/weather/mod.rs:131-144` | `drive_wetness` and `update_surfaces` run in `Update`, gated by `in_state(AppState::InGame)` only. No camera term. | no |
| 8 | `crates/opts-game/src/in_game/weather/surfaces.rs:75-131` | `update_surfaces`: `state = wanted_state(...)` with `state.wet = Wetness`; writes `wet` to every `GroundMaterial` (lines 99-109) and to every spline material from `job.spline_material_handles()` (lines 115-130). Full pass when the state changes, else a 0.5 s scan (`SCAN_S`, line 18). | no |
| 9 | `crates/opts-world-load/src/job.rs:26-27` | `spline_material_handles()` returns `spline_materials.values()`. Entries are removed only in `forget_parsed` (`crates/opts-world-load/src/reload/bookkeeping.rs:56-58`), not by tile unload or camera distance. | no |
| 10 | `crates/opts-world-load/src/tile_ground/water_splines/splines.rs:12-57` | Spline material is created once per `(sli, texture index)`; the texture comes from `loader.texture(&t.file, tex_dirs)` (line 35), so the snow or dry file is chosen at creation. | no |
| 11 | `crates/opts-bevy/src/ground_material.rs:83-87` and `:111` | `GroundExtension.wet` (binding 111): x wetness, y puddles, z snow cover. | no |
| 12 | `crates/opts-bevy/src/shaders/ground_layers.wesl:72-87` | Shader: `wet.x` darkens and smooths, `wet.z` mixes the base colour to `snow_colour` and sets roughness 0.85. No distance, fade or view term. The detail texture (lines 50-55) has no distance term either. | no |
| 13 | `crates/opts-world-load/src/ground.rs:79` | Ground material is created with the default (zero) `wet`; step 8 fills it on the next change or scan, so a new tile can be dry for up to 0.5 s. | no |
| 14 | `crates/opts-bevy/src/reflections/wet.rs:73-104` | `apply_wet` writes only object materials (wet objects, `[moisture]`), not the ground; the ground is left to step 8 (comment at line 104). | no |

### Snow state: scenery models and trees

| # | File:line | What it does | Distance? |
| :-- | :--- | :--- | :--- |
| 15 | `crates/opts-world-load/src/scenery_objects.rs:129-146` | `sync_scenery_clock` (fn at line 129): each frame sets `season::set_snow_cover(snows(precip_type))`. | no |
| 16 | `crates/opts-bevy-season/src/lib.rs:18-47` | `snows()` (precip type 2), the global `SNOW_COVER` flag, and `variant_folders`: under snow, `WinterSnowfall` then `WinterSnow` are searched first. | no |
| 17 | `crates/opts-bevy/src/model/texture_load.rs:142-152` | `texture()` reads `season::snow_cover()` and picks the file for the current state. | no |
| 18 | `crates/opts-bevy/src/model/texture_load/texchange.rs:12-23` | Texchange master lookup under the same cover state. | no |
| 19 | `crates/opts-bevy/src/model/texture_load.rs:182-190` | A decoded texture is recorded in `season_refresh` with its file for both states. | no |
| 20 | `crates/opts-bevy/src/model/season_refresh.rs:117-135` | `refresh_loaded` swaps every recorded image asset to the current state; `refresh_season_textures` runs each frame. It does not read the camera, so all LOD groups and all objects get the same texture. | no |
| 21 | `crates/opts-bevy/src/scenery_runtime/scripts.rs:47-73` | `HostValues.snow_visible` = 1 while `PrecipType` is snow. | no |
| 22 | `crates/opts-bevy/src/scenery_runtime/effects.rs:132` | `HostVar::Snow` read by `[visible]` rules (`read_var`), used by script-driven mesh show/hide. | no (the value); see rows 25-27 for timing |

### Distance and LOD rules that could switch what is drawn on trees and objects

| # | File:line | What it does | Distance? |
| :-- | :--- | :--- | :--- |
| 23 | `crates/opts-bevy/src/scenery_runtime/lod.rs:17-22`, `:96-124` | `[LOD]`: `SceneryLodMode::Camera` picks the band by screen size from the active camera (`d = distance / bias`, `graphics.detail_distance`). Only one group is `Visibility::Inherited`, the rest `Hidden`. Switching band swaps the whole mesh group. If a band's mesh uses a texture with no `WinterSnow` variant, snow would show only in some bands. This is the one distance rule that changes which mesh (and so which texture) is drawn. Whether any LOD mesh lacks a snow variant cannot be checked from code. | **yes** |
| 24 | `crates/opts-bevy/src/scenery_runtime/draw_distance.rs:9-11`, `:35-41`, `:53-90` | `SceneryDrawDistance`: an object root beyond `limit` (bounding sphere, `is_culled`) is set `Hidden`, and comes back `Inherited` 20 m inside the limit (hysteresis). It hides whole objects; it does not change their snow. The game's setting value and where the system is registered were not traced. | **yes** |
| 25 | `crates/opts-bevy/src/scenery_runtime/tick.rs:21-22`, `:44-49` | Script tick bands: within 250 m every frame, 250 to 1000 m every 0.25 s, beyond 1000 m every `MAX_STEP_S` = 2 s. | **yes** |
| 26 | `crates/opts-bevy/src/scenery_runtime/tick/objects.rs:28-37` | Per-object `interval` from that band (camera-based); `max_ticks_per_frame` 1000 (`tick.rs:49`) caps ticks per frame. | **yes** |
| 27 | `crates/opts-bevy/src/scenery_runtime/tick/one.rs:6-26` | `due()`: a scripted object is due after `pending_s >= interval`. A change of `snow_visible` is not a trigger; only `night` changes and the timer are. An unscripted object with `[visible]` rules is re-evaluated only on a night change (and once at the first tick), not on a snow change. So a snow-driven `[visible]` switch on a far scripted object lands up to 2 s late; on an unscripted one it may not follow a snow change at all (to verify). | **yes** (scripted case) |
| 28 | `crates/opts-bevy/src/scenery_runtime/spawn.rs:44-58` | `needs_runtime` decides which objects get the runtime state (scripts, lights, LOD, `[visible]`, animations). | no |
| 29 | `crates/opts-game/src/in_game/weather/fog.rs:26-47`, `:91-120` | `DistanceFog` on the drive camera blends far geometry towards the sky's horizon colour. Far snow-covered and bare objects both fade towards a pale colour; this can make far snow look different from near snow, but it changes no material. | **yes** (fog by distance) |
| 30 | `crates/opts-game/src/in_game/weather/puddles.rs:10-15`, `:30-34`; `crates/opts-bevy/src/weather/effects/surface.rs:42` | Puddles are placed in a ring around the camera (4 m to 55 m, dropped beyond 75 m) and are suppressed under snow cover. They are on the ground, not a snow state, but they come and go with camera distance next to snow. | **yes** |

### Findings

- The snow state itself (`snow_percent`, `wanted_state`, `surface_state_for`, `road_surface`, the ground shader's `wet.z`, the `WinterSnow` texture swap, and the snow flag `snow_visible`) is one global value per frame. None of the road, ground and texture path (rows 1 to 22) reads the camera distance. Roads and footpaths have no distance rule on this path at all.
- The distance rules that could make snow on trees and scenery appear or disappear are: the `[LOD]` band switch (row 23), the draw-distance hide (row 24), and the script tick bands that delay a snow-driven `[visible]` rule (rows 25 to 27). Rows 23 and 27 are the ones that can change what is drawn; row 24 only hides whole objects.
- Row 27 may be a defect separate from distance: an unscripted object with a snow `[visible]` rule may not follow a snow change. Not verified; needs an asset check or a test.
- Rows 29 (fog) and 30 (puddles) are distance rules next to snow that could be taken for snow cover.

### Could not verify without a game run or the assets

- Whether any `[LOD]` band mesh of the trees in Berlin-Spandau uses a texture without a `WinterSnow` variant (row 23). Needs a read-only check of the OMSI texture folders by file name, and a game run with the LOD setting.
- The value of the game's draw-distance setting, and where `SceneryDrawDistance` is set and the system is registered (row 24).
- Whether the captured road snow comes from the texture swap or the tint (rows 5-6), and whether the far view is the fog (row 29). Only a capture at three distances with `sim.get` output can tell.
- Whether the observed flicker is a timing delay (row 27) or a real LOD switch (row 23).

### Story 3.1 checkbox

The first checkbox stays open. The list covers the code path (rows 1 to 30) with file and line, but it does not name a distance rule that switches the snow cover on the roads or the ground. The only candidates that can change what is drawn on trees are the LOD band switch and the draw-distance hide, and neither is confirmed as the cause without the asset and game checks above. The second checkbox (three captures) needs a game run and is not done.

## Done when

- The snow cover does not change with the camera distance, or the change is a documented rule, and the owner has looked, and the gates pass.

## Research (2026-12-24)

Desk note: [../research/iss148-2026-12-24.md](../../../dev/research/iss148-2026-12-24.md). Re-checks the code trace (no road or ground distance rule) and sets out the options. The three distance captures stay open and come first.

## Decision brief (2026-12-31)

The owner decided on 2026-12-21 that this is a defect to fix. The open question is which mechanism causes it.

### Q1. Which mechanism makes the snow appear and disappear with distance?

- **Options**
  - A. LOD band switch on trees (trace row 23): a band mesh without a `WinterSnow` texture variant. Benefit: explains tree snow only. Cost: needs a read-only check of texture file names. Risk: low.
  - B. Script-tick delay on a snow-driven `[visible]` rule (rows 25-27): up to 2 s late for far scripted objects; maybe never for unscripted ones. Benefit: a code fix is small if confirmed. Cost: needs a test. Risk: changes timing of all scripts.
  - C. Fog or puddles (rows 29-30), which are distance rules but not snow cover. Benefit: explains what looks like snow. Cost: none to fix. Risk: none.
- **Evidence:** the trace table (ticket lines 53-110) cites `crates/opts-bevy/src/scenery_runtime/lod.rs` and `tick.rs`, among others. **The trace was not re-verified in this pass.** The road and ground path has no distance term, per the trace (and the research note `docs/dev/research/iss148-2026-12-24.md`, 57 lines, not read).
- **Recommendation: first the three captures (Story 3.1, second box), then B or A depending on what the capture shows.** Without the capture, no fix is safe.
- **If the owner defers:** the flicker stays; the cause is unknown.
- **Owner provides:** permission for a game run at three camera distances with the same weather and time, and the `sim.get` output.

**Index hand-off:** Q1 (capture first, then choose the mechanism).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: No fix before the three captures of Story 3.1; they choose between A and B; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

2027-01-02 swarm b07: blocked, Story 3.1 needs three game captures at three camera distances with the same weather and time, and decision 0099 (OPTS-148 Q1) allows no fix before them; they also need the OMSI install
