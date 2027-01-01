# Capture plans for OPTS-148 and OPTS-149 (2026-12-22)

Planning only. No game run, no build, no code change was made for this plan. Each capture
below runs in a later game session. The code pointers were checked against the worktree at
`23ee0091` (branch `agent/weather-capture-plan`) on 2026-12-22. The traces in the issue files
(`docs/dev/issues/OPTS-148-*.md`, `docs/dev/issues/OPTS-149-*.md`) are the source of the
candidate list. Several line numbers in the OPTS-149 trace are stale; the corrected pointers
are given below.

Names used: map `Berlin-Spandau`; presets `Starker Schneefall` (the installed preset for
*Winter Snowfall*), `Winter Snowfall`, `Rainy Afternoon`, `Best Weather` (the installed
*#CAVOK*, *Clear Summer Day* in the code). These are the names the issue files use.

Commands are the control-protocol calls the game exposes: `scene.load_map`, `sim.set_time`,
`sim.get`, `camera.get`, `camera.set_mode`, `camera.look`, `camera.move`, `camera.reset`,
`settings.set`.

---

## OPTS-148: snow on roads, footpaths and trees changes with camera distance

### 1. Hypothesis

The snow state itself has no distance term. Roads, footpaths, ground and the `WinterSnow`
texture swap all read one global value per frame. The distance rules that can switch what is
drawn on trees and objects are:

- **H1 (main): `[LOD]` band switch.** The band is picked from the camera's screen size
  (`crates/opts-bevy/src/scenery_runtime/lod.rs:96-124`). Switching band swaps the whole mesh
  group, so if one band's mesh uses a texture with no `WinterSnow` variant, the snow appears
  and disappears with distance. Whether such a mesh exists is an asset question, not a code
  question.
- **H2: delayed snow `[visible]` rule.** A snow change does not wake a scripted object
  (`crates/opts-bevy/src/scenery_runtime/tick/one.rs:6-26`). Far objects tick every 2 s
  (`scenery_runtime/tick.rs:21-22`, `:44-49`), so a snow-driven show or hide lands late, not at
  the moment of the change. This explains a lag, not a steady appear and disappear. Also check
  an unscripted object with a snow `[visible]` rule: the issue trace says it may not follow a
  snow change at all (unverified).
- **H3 (rejects the issue as a state bug): fog and puddles.** `DistanceFog`
  (`crates/opts-game/src/in_game/weather/fog.rs:26-47`, `:91-120`) fades far geometry to a pale
  colour, and puddles are placed in a ring around the camera
  (`crates/opts-game/src/in_game/weather/puddles.rs:10-15`, `:30-34`). Both change how far snow
  looks, but neither changes the snow material. If the captures match H3, the fix is a
  documented rule, not a state change.
- **Road snow:** the road path has no distance rule
  (`crates/opts-bevy/src/weather/effects/surface.rs:29-59`,
  `crates/opts-game/src/in_game/weather/surfaces.rs:75-131`). If the road snow changes with
  distance, the cause is H3 (fog) or the wet-ground fade, not the snow state.

### 2. Capture steps

Setup (once):

1. Start the game. Set the graphics settings to the defaults for snow and rain
   (`graphics.snow_intensity` 100, `graphics.rain_intensity` 100). Record the values with
   `settings.get` before and after.
2. `scene.load_map` with path `Berlin-Spandau`, `weather` `Starker Schneefall`, and a fixed
   `time` (for example `12:00`) and `date`. Use the same vehicle as the issue captures (the
   Berlin-Spandau capture of 2026-12-08 used a bus; record its name).
3. Wait for the load. Call `sim.get` and record `weather`, `weather_canonical`,
   `precip_type`, `precip_rate`, `snow`, `clock`, `date`.
4. Pause the simulation (`sim.get` shows the pause state). Hold the time and weather for all
   three captures.

Three camera distances, one object each:

Pick one snowy side-road spot with trees on it, as in the 2026-12-08 close capture, and one
open road or footpath section. Record the object's position from the map or the stop name.

| Distance | Camera mode | How to place | Record |
| :--- | :--- | :--- | :--- |
| near, about 10 m | `cockpit` (`camera.set_mode cockpit`) | Stop the bus with the tree in the windscreen, about 10 m away. | `camera.get` transform |
| mid, about 60 m | `external` | `camera.set_mode external`, then `camera.look` and the zoom so the same tree fills the same share of the frame as the near view. | `camera.get` |
| far, about 250 m | `external` | Same look direction; move the camera (free roam, `camera.set_mode free`, then `camera.move`) or drive, so the tree is about 250 m away. Record the distance from the camera transform and the tree position. | `camera.get` |

Per distance, do all of the following:

1. Set the camera with the calls above. Wait three frames. Call `camera.get` and `sim.get`.
2. Take a still frame of the same tree and road section. Save it outside the repo under
   `/home/user/opts-scratch/weather/iss148/<distance>.png` (create the folder).
3. Repeat the step for a second tree (a tree with no snow flag in the first capture, if one
   exists) to see whether H1 splits trees by band.
4. Repeat the three distances with `sim.set_time` `weather` `Starker Schneefall` for a second
   time of day (`sim.set_time` with `seconds` in the afternoon) only if the first set is
   unclear.

Also do:

5. Gate test for H2: from the far distance, with the snow setting, move the camera to near
   and back to far in steps of 0.5 s. Note any tree that changes between frames, with the time
   of the change against the 2 s tick band.
6. The snow state check: on the same frames, `sim.get` `precip_type` and `snow` stay constant.
   If they change with the camera, the cause is not the weather and the plan is wrong.

Keep the logs: the game log lines around each capture, and any warnings from
`opts_logging` (the status call includes them).

### 3. What confirms or rejects each hypothesis

- **H1 confirmed:** the same tree shows snow at one distance and bare bark at another, and
  the change happens at a band boundary. Check the band in the object's `[LOD]` (the game
  log or the object's `.sco` by file name, read-only) and the texture folders of the mesh
  behind the bare band: a band whose texture has no `WinterSnow` file. **Rejected** if all
  bands show snow, or if the snow changes without a band change.
- **H2 confirmed:** the snow `[visible]` object appears or disappears 0 to 2 s after the
  camera moves past the 250 m or 1000 m threshold, and the lag matches the tick band. Check the
  timestamps in the captures. **Rejected** if the change is instant at all distances, or if
  an unscripted object changes at the same time as a scripted one.
- **H3 confirmed:** the pixels of the snow (white values, the snow colour on the road) become
  paler at the far distance in the same way as the fog colour; the object's material values
  (the `wet` snow cover) do not change. Compare the pixel colour of a fixed patch against the
  sky colour at the far view. **Rejected** if the snow colour of a patch differs at the same
  distance in two captures, or if the material changes.
- **Road snow:** the road snow colour is the same at all three distances after fog is
  accounted for. **Rejected** if the road tint changes between frames with no camera move.

Record each result as a short table in the work item: capture name, distance, band, snow
yes or no, `sim.get` values.

### 4. Minimal code change if confirmed, and the test that fails first

- **If H1:** make the snow texture variant follow the object (not the band) so that every
  `[LOD]` band uses the snow file when one exists. The place is the texture selection,
  `crates/opts-bevy/src/model/texture_load.rs:142-152` and
  `crates/opts-bevy/src/model/texture_load/texchange.rs:12-23`. Test that fails first: a
  unit test in `crates/opts-bevy/src/model/texture_load/` (or next to `variant_folders` in
  `crates/opts-bevy-season/src/lib.rs`) that builds the texture path for each band of a
  `[LOD]` group under snow cover and asserts that each band resolves to its `WinterSnow`
  file. It fails on the parent commit for a band whose file is missing from the variant
  lookup. The fixture is a small tree in `crates/opts-bevy/tests/` with one band that has the
  variant and one that does not.
- **If H2:** a snow change must make a scripted object due at once.
  `crates/opts-bevy/src/scenery_runtime/tick/one.rs:6-26` (`due()`) gets a trigger for
  `snow_visible`. Test that fails first: a unit test in the tick tests that sets a snow change
  with `pending_s` below the interval and asserts that `due()` is true. It fails on the parent
  commit because `due()` only reads the night flag and the timer.
- **If H3 only:** no code change for the state. Write the rule in the docs (the fog and the
  puddle ring change how far snow looks) and close the issue as a documented rule, as the
  issue's *Done when* allows.

Do not change the snow state logic (`surface_state_for`, `wanted_state`) for this issue: the
trace found no distance term there.

---

## OPTS-149: precipitation inside the bus cab, and falling snow reads as rain

### 1. Hypothesis

- **H1 (cab rain, main): the particle layer is never hidden in the cab.** The layer is one
  entity with no `ViewScope`
  (`crates/opts-game/src/in_game/weather/precip/layer.rs:55-83`, spawn at `:61-74`), and
  `update_precipitation` (`crates/opts-game/src/in_game/weather/precip/system.rs:13`) hides it
  only when there is no plan. It does not check the camera mode. The particle box is centred on
  the camera (`crates/opts-game/src/in_game/weather/precip.rs:22-24`, `BOX_XZ` 44 m, `BOX_Y`
  20 m). So in the cockpit or the passenger view, rain falls wherever no visible mesh blocks it.
  The cab's outside-only parts are hidden by `apply_view_scope`
  (`crates/opts-bevy/src/view_scope.rs:56-80`), which removes occluders and so opens the
  roof and bulkheads to the particle box.
- **H2 (window overlay): the `Rain_Window` overlay is the source, not the particle layer.**
  The overlays are ordinary model meshes with a viewpoint flag
  (`crates/opts-world-load/src/vehicle/segments/mesh.rs:43`, `:87-89`, `:110-112`). If the
  overlay is flagged 0 or 3, it stays visible in the cab. This is a vehicle-file fact, not
  code. Check in the capture with the overlay setting.
- **H3 (snow streaks): motion, not material.** Snow uses its own dot texture and quad
  (`crates/opts-game/src/in_game/weather/precip/assets.rs:89-94`,
  `crates/opts-bevy/src/weather/effects/precip.rs:28-31`), and the code does not give snow the
  rain material (`system.rs:51`). The streak comes from a flake's drift: with the built-in
  *Winter Snowfall* values (wind 1.5 m/s, `presets.rs:37-44`) the horizontal drift is about the
  same as the fall speed, so a moving flake draws a slanted line. Check a still frame against a
  short clip.

Pointer correction: the OPTS-149 trace cites `layer.rs:253-264`, `system.rs:122-190` and
`system.rs:160-165`. Those ranges do not exist in the current files (`layer.rs` is 83 lines,
`system.rs` is 82 lines). The correct pointers are the ones above.

### 2. Capture steps

Setup:

1. Start the game. Record `graphics.snow_intensity` and `graphics.rain_intensity` (default 100)
   and the window overlay setting (`Rain_Window`, Off, Partial or Full, as the game offers it).
2. `scene.load_map` with path `Berlin-Spandau`, `weather` `Rainy Afternoon`, `time` `14:00`,
   vehicle as in the issue captures. Record `sim.get` fields `weather`, `precip_type`,
   `precip_rate`, `rain_intensity`, `snow_intensity`.

Captures, in this order (same time, same position on the route, sim paused):

| # | Weather | Camera | Setting | What to check |
| :-- | :--- | :--- | :--- | :--- |
| A | Rainy Afternoon | cockpit (`camera.set_mode cockpit`), driver's view | overlay default | Are there streaks on the roof, the bulkheads, the dash, the windscreen inside? Record heights. |
| B | Rainy Afternoon | passenger view (`camera.set_mode cockpit` with `sub` 4, the passenger view number in the control protocol's `camera.reset`) | overlay default | Same check on the passenger side. |
| C | Rainy Afternoon | cockpit | overlay Off, then Full | Separates the particle layer (H1) from the window overlay (H2). Compare A with the Off capture. |
| D | Rainy Afternoon | external (`camera.set_mode external`) | overlay default | The reference: rain outside must be correct. |
| E | Winter Snowfall (shown as `Starker Schneefall`) | cockpit | snow 100 | Are flakes inside the cab? |
| F | Starker Schneefall | external | snow 100 | Still frame and a 2 s clip of falling snow, with `camera.get` (the camera must not move during the clip). |
| G | Best Weather (`#CAVOK`) | external | snow 0, then 200 | Snow setting check. Record `precip_rate` (expected none). |
| H | Starker Schneefall | external | snow 0, then 200 | Snow setting check. Record `precip_rate` after each change. |

Per capture: save the still frame under `/home/user/opts-scratch/weather/iss149/<letter>.png`,
and the clip (if any) under the same folder. Keep the `sim.get` output in a text file in the
same folder.

Scope check (for H1 and H2, without a game run): in the game, check whether the window
overlay is hidden in the cockpit (capture C shows it). Do not open the vehicle file for the
viewpoint flag; the flag is read in the game, not from the file.

### 3. What confirms or rejects each hypothesis

- **H1 confirmed:** in capture A (and E), streaks are visible on the cab roof or the
  bulkheads, with overlay Off as well (capture C) so the window overlay is not the source.
  **Rejected** if the cab shows no streaks with overlay Off and Full, and the streaks come only
  through the windscreen area.
- **H2 confirmed:** streaks appear only with overlay Full or Partial, and not with Off. Then
  the overlay mesh is flagged 0 or 3, and the fix is the vehicle's viewpoint flag or the
  overlay scope, not the particle layer. **Rejected** if the Off capture still shows streaks.
- **H3 confirmed:** the still frame of snow (F) shows a round dot at the same size as the
  flake, and the clip shows a slanted streak. The streak length grows with the camera's drift
  speed. **Rejected** if the still frame already shows a streak, which would mean a rain-style
  texture is used (check `assets.rs:86-94`).
- **Snow setting (issue point 2):** G shows no precipitation for `Best Weather` at any
  setting; H shows more flakes at 200 than at 0. Expected: the setting only scales a snow
  preset. **Rejected** if the snow setting changes the flakes in `Best Weather`.

Record each result in the work item, with the capture letter, the `sim.get` fields and what
was seen.

### 4. Minimal code change if confirmed, and the test that fails first

- **If H1 (the owner's decision is to keep the cab clear, so this is expected):** hide the
  precipitation layer while the camera is inside the vehicle. The place is the layer,
  `crates/opts-game/src/in_game/weather/precip/layer.rs:55-83` (`sync_layer`) or
  `system.rs:13` (`update_precipitation`), with `camera_is_inside`
  (`crates/opts-bevy/src/view_scope.rs:56-59`) as the test. Test that fails first: a unit
  test in `crates/opts-game/src/in_game/weather/precip/tests.rs` that sets the camera mode to
  cockpit and asserts that the layer's `Visibility` is `Hidden` after `update_precipitation`.
  It fails on the parent commit because the layer stays `Visible`.
- **If H2 (overlay):** the overlay's viewpoint flag in the vehicle's model data is the fix,
  or the overlay scope in `crates/opts-world-load/src/vehicle/segments/mesh.rs:87-89`. Test
  that fails first: a test in `crates/opts-world-load/` (or `opts-bevy/src/view_scope.rs`
  tests) that builds an overlay mesh with the flag and asserts it is hidden in the cockpit.
- **If H3 (streaks):** only if the clip shows a rain-style streak from the snow material, a
  dedicated flake material is needed. Write a decision in `docs/decisions/` first, as OPTS-149
  asks. The test that fails first: a unit test in `precip/tests.rs` that checks the snow
  material's texture is the dot texture, not the streak texture. If the still frame is already
  a dot and the streak is motion, no code change is needed; the decision file says so.
- **Snow setting:** if the capture G/H shows the expected result, the change is a message, not a
  code change: a short line in the settings text that says the snow setting has no effect in
  clear or rainy weather (the text is in OPTS-149 trace point 3). The test is a settings-text
  check in `crates/opts-game/src/settings_registry/` that fails if the text is missing.

---

## Notes for the game session

- Run one build and one game session at a time (CLAUDE.md section 4); the game needs the
  `game.lock` and `heavy.lock` locks if the rustrim session is active.
- Scratch files go under `/home/user/opts-scratch/weather`, not `/tmp` (CLAUDE.md section 3).
- The owner decides for OPTS-149 whether the cab must be clear. The capture decides the cause,
  not the outcome.
