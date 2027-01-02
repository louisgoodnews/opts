---
id: OPTS-149
type: bug
title: "Rain shows inside the bus, the snow setting seems to do nothing, and falling snow reads as rain"
status: blocked
resolution: null
priority: low
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [695fed98]
labels: []
created: 2026-12-08
updated: 2027-01-02
---

# OPTS-149: Rain shows inside the bus, the snow setting seems to do nothing, and falling snow reads as rain

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | not assigned (triage) |
| **Status** | blocked: the cab and snowfall captures and the owner look need a game run. |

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

## Trace 2026-12-10 (code only)

Read-only trace on `agent/iss149-cab-precip`. No build, no game run, no capture. The reproduction
checkboxes above stay open: the cab capture needs the game.

### 1. Is precipitation scoped to the outside?

The falling particles are not scoped. The layer is spawned without a `ViewScope`:

- `crates/opts-game/src/in_game/weather/precip/layer.rs:253-264` (`sync_layer`): one entity with
  `PrecipLayer`, `InGameEntity`, `NoFrustumCulling`, no `ViewScope`, no `Visibility` tie to the
  camera mode.
- `crates/opts-game/src/in_game/weather/precip/system.rs:122-190`: `update_precipitation` only hides
  the layer when there is no precipitation plan; it never checks `camera_is_inside`.
- The particle box (`precip.rs:21-24`, 44 m wide, 8 m below to 12 m above the camera) is centred on
  the camera, not on the vehicle.

The window overlays (`Rain_Window_*`, `overlays.rs`) do go through the scope, because they are
ordinary model meshes:

- `crates/opts-world-load/src/vehicle/segments/mesh.rs:43`: `ViewScope::of(mesh_def.viewpoint)` is
  computed for every model mesh, overlay parts included.
- `crates/opts-world-load/src/vehicle/segments/mesh.rs:87-89`: `decorate` inserts the scope when it
  is `Some`, which is the case for a mesh with viewpoint 1 or 2 only.
- `crates/opts-world-load/src/vehicle/segments/mesh.rs:110-112`: the overlay kind is inserted too.
- `crates/opts-bevy/src/view_scope.rs:56-80`: a `ViewScope` with `outside` only is hidden in the cab.
  So a window overlay whose model mesh is flagged viewpoint 1 is hidden inside, and one flagged 0 or
  3 stays visible.

Whether a given overlay mesh has flag 1, 2 or 0/3 is in the vehicle model file, not in the code.
Not checked here.

**From the code alone:** rain can be visible inside the cab. The particle layer is never hidden for
the cab, and it is only occluded where a visible mesh stands in front of it. The cab view hides the
outside-only hull (`view_scope.rs`), which removes occluders. That leaves the parts of the cab with no
visible mesh (for example a roof or a bulkhead flagged 1 only) open to the particle box, so rain can
appear to fall inside the bus. This is a hypothesis for the capture to test, not a confirmed cause.

### 2. Which material and mesh the flakes and drops use

Both kinds share one quad mesh and differ in texture and material:

- `crates/opts-game/src/in_game/weather/precip/assets.rs:56-73` (`quad_mesh`): one mesh of
  camera-facing quads for rain and snow alike.
- `assets.rs:86-88`: rain uses a 4 x 32 px streak texture, a tall thin band (`powf(0.7)` and
  `sin^1.4` falloff). This is the "rain-style drop" texture.
- `assets.rs:89-92`: snow uses a 16 x 16 px radial dot, falling off from the centre.
- `assets.rs:93-94`: two materials, `state.rain` and `state.snow`, both from `material()`.
- `assets.rs:36-45`: `unlit`, `AlphaMode::Blend`, `cull_mode: None`, for both.
- `assets.rs:48-53` (`base_colour`): snow is white with alpha 0.9; rain is bluish with alpha 0.45.
- `crates/opts-game/src/in_game/weather/precip/system.rs:160-165`: the material is picked from
  `plan.kind`, so snow gets the snow material. The rain material is not used for snow.

The geometry, from `crates/opts-bevy/src/weather/effects/precip.rs:28-31`:

| | rain | snow |
| :--- | :--- | :--- |
| quad (width x length) | 0.025 m x 0.8 m | 0.08 m x 0.08 m |
| fall speed | 9.0 m/s | 1.4 m/s |
| drift (wind x damping) | wind x 0.6, capped at 1.5 x fall | wind x 0.9, capped at 1.5 x fall |

Corners: `geometry.rs:63-77` (`rain_corners`) builds a strip along the fall axis; `geometry.rs:81-84`
(`flake_corners`) builds a square facing the camera. Snow also flutters by 0.35 m
(`geometry.rs:52-56`).

**What makes snow read as rain streaks:** the code does not give snow the rain material, so the
issue's hypothesis is not what the code does. The likely cause is motion. With the built-in *Winter Snowfall* values (wind 1.5 m/s, see point 3; the installed *Starker
Schneefall* file may differ and is not read here) the horizontal drift is about 1.35 m/s against a
fall of 1.4 m/s. Each flake therefore moves on a diagonal of about 45 degrees at roughly 2 m/s. A
still frame shows a soft dot, but a captured video or a motion-blurred frame shows a short slanted
streak. A second factor: the flake is only 8 cm and the soft texture fades fast, so at a distance it
is a few pixels and looks like a streak when it moves. The capture must check this against a still
frame.

### 3. The snow setting and the presets

- The settings: `graphics.snow_intensity` (`crates/opts-game/src/settings_registry/builtin/graphics/water_weather.rs:104`)
  and `graphics.rain_intensity` (`water_weather.rs:89`), both 0 to 200 percent, default 100. They
  become `WeatherEffects::snow_percent` and `rain_percent`
  (`crates/opts-game/src/settings_registry/live/render.rs:90-91`).
- `crates/opts-bevy/src/weather/effects.rs:58-76`: `snow_factor` scales the rate only when the
  current precipitation is `PrecipKind::Snow`. For rain or no precipitation the factor is 1.
  The scaled rate is clamped to 0 to 1.5.
- `crates/opts-bevy/src/weather/effects/precip.rs:22-27`: no precipitation, a rate of 0 or a zero
  budget gives no plan. So at snow intensity 0 the flakes vanish, and at 200 percent the rate is
  capped at 1.5, which gives the full budget of quads.
- `crates/opts-world-load/src/ai_weather.rs:14-22` (`wanted_state`) and `crates/opts-bevy/src/weather/effects/surface.rs:29-31`:
  the same factor also sets the snow cover of the ground and roads, but only when the wet-ground
  setting is on and the preset has `snow` set (`surface.rs:30-31`).
- Presets, `crates/opts-bevy/src/weather/catalogue/presets.rs:22-44`: *Rainy Afternoon* sets rain
  (intensity 130) and no snow. *Winter Snowfall* sets snow (intensity 150), `snow = true`,
  `snow_on_road = true`, and −3 °C.
- The installed presets are aliased (`crates/opts-bevy/src/weather/catalogue.rs:12-25`):
  *Winter Snowfall* stands for *Starker Schneefall*, *Rainy Afternoon* for *Schmuddelwetter*, and
  *Clear Summer Day* for *#CAVOK*, which the game shows as *Best Weather*
  (`crates/opts-bevy/src/weather/tests/catalogue_tests.rs:91`).

**What a player sees under Best Weather:** the *Clear Summer Day* values have no precipitation, so
`precip_plan` returns `None` and the snow factor is never read. The snow setting does nothing there
by design. The same holds for the ground: `surface_state_for` only uses the snow factor when the
preset has `snow` set.

Text for the player, in plain words for the owner to translate or edit:

> The snow setting changes how much snow falls in a snowy weather. It has no effect in clear or
> rainy weather. Choose a snowy weather, such as Winter Snowfall, to see it.

### 4. What the capture must show

Not done. Story 4.1 stays open. The capture needs the game and a cab camera:

- A cab view (`camera_cockpit`, and the passenger view) in *Rainy Afternoon* and in *Winter
  Snowfall*, with the `sim.get` output for the weather and the settings: `precip_type`,
  `precip_rate`, `snow`, `rain_intensity`, `snow_intensity`, and the overlay setting. Show whether
  rain streaks are on the cab roof, the bulkheads or the windscreen, and at which heights.
- The same cab view with the window overlay setting set to *Off* and then *Full*, to separate the
  particle layer from the window overlay mesh.
- The external view in the same weather, for comparison.
- A still frame and a short clip of snowfall from the cab, to separate a flake's shape from its
  motion streak.
- The snow-setting check: *Best Weather* with snow intensity 0 and 200, and *Winter Snowfall* with
  the same two values, with `precip_rate` in the `sim.get` output.

The owner decides whether the cab view must be clear of precipitation, or whether it is accepted.
The decision file under `docs/decisions/` is not written: the answer to point 2 depends on the
motion-streak question, which only a clip can settle. If the clip shows that snow has its own dot
and is not drawn with the rain material, no new material is needed, and a decision may be unnecessary.

## Research (2026-12-24)

Desk note: [../research/iss149-2026-12-24.md](../../../dev/research/iss149-2026-12-24.md). Confirms that the cab particle layer has no view scope and that snow has its own dot material. The cab capture and the snow-streak clip stay open.

## Decision brief (2026-12-31)

The owner decided on 2026-12-21 to keep the cab clear of precipitation. The snow-setting and streak questions are still open.

### Q1. How is rain kept out of the cab?

- **Options**
  - A. Exclude the falling-particle layer when the camera is inside the cab (hide or cull it by camera mode). Benefit: the cab is clear, as decided. Cost: a camera-mode check in the precipitation system. Risk: rain through the windscreen may disappear too; check the window overlay.
  - B. Keep the particle layer and rely on the window overlays for the windscreen. Benefit: smallest change. Cost: particles may still reach the cab if a roof or bulkhead mesh is hidden. Risk: the defect stays.
  - C. Accept the behaviour and record it. Contradicts the owner's 2026-12-21 decision; not recommended.
- **Evidence:** `crates/opts-game/src/in_game/weather/precip/layer.rs:253-264` (layer without a `ViewScope`) and `system.rs:122-190`. Verified 2026-12-31: a grep finds no `camera_is_inside` in `precip/system.rs`. The window overlays go through `ViewScope` (`crates/opts-bevy/src/view_scope.rs:56-80`, cited, unverified). The flag of the overlay mesh (viewpoint 0, 1, 2 or 3) is in the model file; not checked.
- **Recommendation: A**, and check the windscreen with the overlay setting (Off, Full).
- **If the owner defers:** rain may appear in the cab, which the owner rejected.
- **Owner provides:** a cab capture in rain and in snow (the cab view is not yet captured).

### Q2. Do snow flakes need their own material?

- **Options**
  - A. No. The code already gives snow its own dot material (`precip/assets.rs:89-92`, cited; the trace says snow is not drawn with the rain material). Benefit: no change. Risk: none if the clip agrees.
  - B. Give flakes a motion-independent look (a decision file under `docs/decisions/`). Cost: work for a possible artefact.
- **Recommendation: A, after a short motion clip.** The streak may be motion blur (the drift about 1.35 m/s against a fall of 1.4 m/s, per the trace), not the material.
- **Owner provides:** one still frame and one short clip of snowfall from the cab.

### Q3. Wording of the snow-setting rule for the player

- The ticket proposes: "The snow setting changes how much snow falls in a snowy weather. It has no effect in clear or rainy weather. Choose a snowy weather, such as Winter Snowfall, to see it."
- **Options:** (A) accept the wording; (B) show an in-game message when the setting has no effect.
- **Recommendation: A**, and add B only if the owner wants a message.
- **Owner provides:** approval of the wording (in German as well, if the game text is German).

**Index hand-off:** Q1 (hide particles in the cab, after a capture) is the most important.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Hide the falling particles when the camera is in the cab, and check the windscreen with overlay Off and Full; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: No new snow material; record a short motion clip first; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: Accept the proposed wording, in English and German; no in-game message; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Swarm b08 (2027-01-02)

2027-01-02 swarm b08: blocked, the cab and snowfall captures and the owner look need a game run. Checked on `origin/master`: Story 4.1 captures are missing; the falling-particle layer still has no cab check (no `camera_is_inside` under `crates/opts-game/src/in_game/weather/`). Code work still open (decision [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md)): hide the particles in the cab and add the snow-setting wording in English and German. Done when needs the cab view and the owner look.
