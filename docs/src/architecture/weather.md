# Weather

Status: implemented on branch `agent/weather` (2026-10-17). Before this, weather was five hard-coded
presets that changed the sky attenuation, the fallback light and the temperature; fog,
clouds, precipitation and wet ground were not rendered
([session environment](session-environment.md) §3, [environment formats](../formats/text/environment.md)).

The data comes from OMSI's own preset files (`Weather/*.owt`, `Weather/clouds.cfg`, localised
`Weather/<Name>_<LANG>.dsc`, scenario `Situations/*.osn.owt`). Everything is evidence-based on the
installed corpus (9 presets, 84 `.owt` files in all); what the files do not tell stays marked ❓.

## 1. Data flow

```text
install Weather/*.owt, clouds.cfg, *.dsc          builtin presets (no install / old ids)
                    │                                        │
          opts_core::formats::weather ── WeatherFile, CloudCatalogue, WeatherText
                    └──────────────────┬──────────────────────┘
                              opts_bevy::weather::WeatherCatalogue  (resource, list + aliases + names)
                                       │ resolve(id)
        EnvironmentChange{weather:id} ─▶ SessionEnvironment ─ conditions: WeatherConditions (derived)
                                       │
   ┌────────────┬───────────────┬──────┴───────┬───────────────┬────────────────────┐
 light_scales  sky veil      fog params     cloud layer     precipitation       ground wetness / snow
 (one fn)     (sky.rs)    (DistanceFog)    (plane+drift)  (budgeted quads)   (GroundMaterial.wet, roads)
                                       │
                         SceneryClock / vehicle scripts: Weather_Temperature, Weather_AbsHum,
                         PrecipType, PrecipRate
```

`SessionEnvironment` stays the only holder of the session weather and `EnvironmentChange` its only
writer. It stores the preset id string (saves, history, `sim.set_time` unchanged) and the
**resolved** `WeatherConditions`. Conditions are re-derived when the weather id changes and when
the `WeatherCatalogue` resource changes (the install is found after the first frame). A weather
change is a jump (bumps `revision`), so the sky rebuilds at once and every effect below follows in
the next frame. No effect keeps its own copy of the weather.

## 2. Presets, ids and aliases

* **Stable id = file stem** of the `.owt` (`Sommerlich`, `#CAVOK`, `Ueberfrierende Naesse`). The
  display name is the `[name]` of `<stem>_<LANG>.dsc` for the UI language (`de` → `DEU`,
  `en` → `ENG`, `fr` → `FRA`, `hu` → `HUN`, `pl` → `POL`), else the English one, else the
  `[name]` of the `.owt` (angle brackets stripped).
* With an install the wizard and the pause page list its presets (sorted by file name, `#CAVOK` first). Without one they list the five built-in presets.
* The five **built-in ids** (`Clear Summer Day`, `Overcast Autumn`, `Rainy Afternoon`,
  `Winter Snowfall`, `Autumn Morning Fog`) keep working everywhere (old saves and drive history):

  | Old id | With the install | Without |
  | :--- | :--- | :--- |
  | Clear Summer Day | `Sommerlich` | built-in clear (15 °C, no fog, no clouds) |
  | Overcast Autumn | built-in overcast (no install preset is overcast and dry) | same |
  | Rainy Afternoon | `Schmuddelwetter` | built-in overcast rain |
  | Winter Snowfall | `Starker Schneefall` | built-in overcast snow, −3 °C |
  | Autumn Morning Fog | `Bodennebel` | built-in fog (300 m) |

  An alias resolves at read time; the stored string is never rewritten, so a save keeps what it
  had. An unknown id (an install was removed) falls back to the first listed preset.

## 3. What each `.owt` field drives

| Field | Drives | Status |
| :--- | :--- | :--- |
| `[name]`, `[description]` | UI name and description (`.dsc` first) | ✅ |
| `[fog]` visibility, density | `DistanceFog` (exponential-squared, 2 %-contrast at the visibility; density factor → contrast threshold 2 % … 10 %), the fog colour from the sky's horizon colour, the sky's own veil toward that colour, a share of the sun attenuation | ✅ |
| `[wind]` direction, speed | cloud drift (×3 for height), rain/snow slant and flutter, script/Rust API `wind_*`. Direction is **where the wind comes from**, degrees clockwise from north (`Sommerlich` = 70°, "light east wind"); speed in m/s (storm 18.9) | ✅ unit by plausibility ❓ |
| `[temp]` temperature, dew point | `Weather_Temperature`; `Weather_AbsHum` from the dew point (Magnus), frost flag for snow-on-ground | ✅ |
| `[press]` | stored, exposed in `SessionEnvironment` (no consumer: no script variable is documented) | ❓ |
| `[clouds]` type, base height | cloud layer: texture and size from `clouds.cfg`, base height above the camera, cover class `sct`/`ovc`; `-1` = none | ✅ |
| `[precip]` type, intensity | rain/snow particle system; intensity/255 is `PrecipRate` and scales the number of particles; values 3–5 unknown | ✅ / ❓ |
| `[groundwet]` | wetness of the ground and of the road surfaces (see §6) | 🟡 ❓ |
| `[snow]` | white tint on ground (cover 0.85) | 🟡 |
| `[snowOnRoad]` | the same tint on road (spline) materials | 🟡 |

### ❓ Unknown fields (kept in the type, not used for more than the table says)

* `[groundwet]` three numbers (observed: `0 0 0` dry, `30.6 255 0` rain, `78 255 115.9` soaked,
  `77.9 133.2 20.9` icy wet, `1.7 255 0` snow): we use *the second / 255* as wetness and *the third
  / 120* as puddle coverage. The first is unused. All three meanings are guesses.
* `[precip]` the last three values (`0 -2 0` in all but the `32`-baseline files): kept, unused. The
  second value is an intensity only for type ≠ 0 (`Ueberfrierende Naesse` has type 0 and 192:
  ice on the ground without precipitation ❓).
* `[press]` has no known consumer. `[fog]`'s second value is a unitless thickness factor
  (`0.5 … 1`), not metres; it feeds the sun attenuation, the contrast threshold and the
  ground-fog layer thickness estimate (§5a ❓).
* Cloud cover of `sct` types: we read the digit of `Cumulus 1/2/3` as 0.25/0.4/0.55 ❓.

## 4. Light: one function

`opts_bevy::weather::light_scales(&WeatherConditions) -> LightScales { sun, ambient }` is the only
place where weather scales the existing sun illuminance and ambient brightness (`sky.rs` calls it
through `SessionEnvironment::attenuation()`/`ambient_attenuation()`; the lighting workstream can
adopt or replace it). Overcast (cover 1) gives sun 0.55 and ambient 0.8 exactly as before.
Effective cover = max(cloud cover, precipitation (0.5 + 0.5·rate), fog share); sun = 1 − 0.45 ·
cover; ambient = 1 − 0.2 · cover. The fallback light (`world.rs`) uses the `WeatherKind`
classification of the conditions.

## 5. Rendering and budget

| Effect | Implementation | Setting (default) | Cost |
| :--- | :--- | :--- | :--- |
| Fog | `DistanceFog` on the in-game camera; none when visibility > 15 km; ground fog (≤ 150 m) is a low layer, §5a | `graphics.weather_fog` (on) | free (GPU, per-fragment blend) |
| Clouds | one 48×6 vertex disc at the base height (radius 950 m, alpha fade at the rim), unlit, texture scrolls with `uv_transform` | `graphics.weather_clouds` (on) | 1 draw call, ~300 vertices |
| Precipitation | one dynamic mesh of quads rebuilt each frame around the camera (rain: velocity-aligned streaks, snow: billboards); particles are a pure function of (seed, time) wrapped in a 44 m box, no state | `graphics.weather_precipitation` (`off`, `low` 1500, `medium` 3000, `high` 6000 quads; default `medium`) | O(active quads) CPU, ≤ 6000 × 4 vertices written per frame, 1 draw call |
| Wet ground | `GroundMaterial.extension.wet` (existing shader), road materials via a global factor | `graphics.weather_wet_ground` (on) | on change only |
| Snow tint | `wet.z` in the ground shader, road base colour | with wet ground | on change only |

**Colours are scene-linear** and come from one function, `opts_bevy::weather::weather_look` (fog colour, cloud and precipitation brightness); a later HDR camera needs a change there only.

Effects use real time (not `Time<Virtual>`), so a weather preview on the paused Environment page
animates. Disabling a setting takes effect live (`SettingChanged`).

## 5a. Ground fog (a height-limited layer)

`Bodennebel` (`[fog] 75 1`) is a low layer, not a wall of fog: standing in it you see 75 m, from
above it you see the ground below the layer and the clear sky. The rule:

* **Which presets.** Visibility ≤ `FOG_LAYER_MAX_VISIBILITY_M` (150 m) is ground fog. Dusk fog
  (500 m), storm (700 m), rain/snow haze and the built-in 300 m fog stay fog everywhere, exactly as
  before. The `.owt` has no layer flag ❓; the corpus has one ground-fog preset.
* **Thickness T** (`fog_layer_thickness`): the second value is a factor, not metres, so
  `T = clamp(0.4 · visibility · (0.5 + 0.5 · factor), 25, 200)` m (`Bodennebel`: 30 m) ❓.
* **Model** (`ground_fog(visibility, T, height, pitch) -> FogParams`, pure, in `opts_bevy::weather`).
  `DistanceFog` knows only the distance `d` to a fragment. A ground fragment seen from height
  `h > T` is reached by a ray that spends `T·d/h` of its length in the layer, so the layer is
  distance fog with the visibility multiplied by `h/T`, whatever the pitch (exact for the ground,
  approximate for things standing on it). Between `0.5·T` and `2·T` the factor goes `1 … 2` by a
  smoothstep (continuous, monotonic); `h ≤ 0.5·T` is today's fog. The pitch term: looking up from
  above the layer the ray never enters it, so the visibility grows up to 4× at +15° (smoothstep).
  The camera height is above the terrain under the camera (`GroundIndex::terrain_at`, the last
  known ground if no tile is loaded, else 0), measured each frame by `fog::measure_fog_view`
  into the resource `GroundFogView` (also shown by `sim.get`).
* **Sky.** The dome is not distance fog; its texture veil follows the same function: the fog part
  of `sky_veil_clear` is scaled by `1 − sky_clear·(1 − rim)`, `sky_clear` = the smoothstep above
  (0 inside the layer, 1 from `2·T`), `rim = 0.5·(1 − elevation/8°)²` (a hazy rim, 0 above 8°).
  The clear colour moves from the fog colour to the horizon colour with `sky_clear`. The sky is
  rebuilt when `sky_clear` changes by 1/32. Clouds and precipitation are unaffected.
* **Choice of falloff.** `Exponential` would be exact for the ground but its density is the same
  everywhere, so the ground under the camera is veiled as much as the far one; keeping
  `ExponentialSquared` (the existing shape) leaves the near ground clearer. `Atmospheric` needs
  extinction and inscattering colours per channel and no height. No new shader, no cost beyond a
  uniform write when the density moves by more than 0.1 %.
* **Result** (offscreen probe, `Bodennebel`, 30 m layer): at 2 m the image is as before (white-out
  beyond about 75 m); at 70 m looking at the horizon the frame shows ground beyond 360 m, all fogged
  (a 15° slant through the layer is 116 m of fog), the sky unveiled; looking down at 35° the
  ground under the camera is hazy but visible (about half veiled, the exponential would give 79 %).
* `sim.get` → `weather_conditions` shows `fog_layer_m` (`null` outside ground fog),
  `fog_effective_visibility_m`, `fog_camera_height_m`, `fog_sky_clear`.

## 5b. Fog colour (UAT 2026-10-18: "kinda like hell is upon us")

The first ground-fog UAT found the scene tinted yellow, orange and olive with a low sun. Causes
and the rules that replaced them:

* **Hue of the horizon.** The fog colour was the sky's horizon colour with only 40 % of its chroma
  taken out, so a sunset horizon coloured the whole fog. Now `fog_color` removes
  `thick·(0.6 + 0.35·thick)` of the chroma (about 94 % in thick fog), caps the saturation at
  `1 − 0.8·thick` (`FOG_MAX_SATURATION` 0.2 in thick fog) and scales the luminance by 0.95: fog is
  grey-white with at most a hint of the sky. Its luminance still follows the horizon texture (and
  so the sun's elevation) and is never higher than the horizon's: dark at night, darker at dusk.
  In clear air nothing changes.
* **Tonemapper.** The clear colour is written already compensated for the camera's tonemapper
  (`look::hdr_clear_color`), the `DistanceFog` colour was not, so far geometry faded into a
  different colour than the sky behind it. The fog colour now goes through the same compensation
  using the camera's own `Tonemapping` (HDR or LDR: Bevy blends the fog before the tonemapper in
  both).
* **Haze volume.** The sun-ray `FogVolume` (lighting system, section 6) took its density from the
  visibility up to 0.05 per metre: a second, thick fog whose in-scattering has the *sun's* colour
  (orange at a low sun) over the whole 200 m around the camera. `HAZE_MAX` is now 0.008: the shafts
  of a foggy morning remain, the tint does not. The distance fog alone is the fog.
* **Not changed / open.** No separate fog tint or strength setting (the colour is derived; a
  setting would be a new `graphics.*` key: not added). The fog is not lit by the ambient light, only
  by the horizon texture's brightness ❓. Tests: `fog_is_never_strongly_tinted_whatever_the_horizon`,
  `fog_luminance_rises_with_the_sun_and_never_exceeds_the_horizon` (weather), the tonemapper
  compensation in `weather::fog` tests, the haze cap in the sun-ray tests.

## 6. Wet ground and snow

The weather is the writer of the reflections prototype's `Wetness` resource (`opts_bevy::reflections::Wetness`, [reflections research](reflections-research.md)): `drive_wetness` sets it from `[groundwet]` (0 when `graphics.weather_wet_ground` is off) and the surfaces system reads it, so there is one wet-ground implementation. The prototype's env-switched standard-material path (`OPTS_REFLECT=wet`) stays a research option; its ground-shader write was removed (the weather writes the uniform, with puddles and snow). The wet path is now a normal setting, default on; its cost is one uniform write on change and a 0.5 s scan of the ground materials, the road materials are touched only on change (the research measured wet surfaces as free within noise).

Wetness `w = groundwet[1]/255`; puddle coverage `0.45 · min(groundwet[2]/120, 1)` clamped (0.45 is the
existing prototype value). Ground uses the existing shader path (darker, rougher→smoother,
puddles). Road materials (`StandardMaterial`s of the splines) get the same global factor: base
colour × `(1 − 0.3·w)` and roughness × `(1 − 0.55·w)`, from their original values captured at first
sight. Snow cover tints the ground toward `(0.92, 0.94, 0.97)` by 0.85 and, with `[snowOnRoad]`,
the roads by 0.7. Objects, roofs and vehicles are not snow-covered (deviation).

### Wetness ramp and object wetness (M-0121, partial)

* **Ramp.** `drive_wetness` no longer flips `Wetness` at once. `surfaces::next_wetness` moves it towards the target with the grip's rate limit (`opts_sim::surface_grip::approach`, 0.5 per second), so a shower takes about 2 s to arrive and a dry spell about 2 s to leave. Ground, puddles and road materials follow the same value.
* **Per-texture flags.** `opts_bevy::texture::TextureFlags::parse` reads `[moisture]`, `[puddles]` and `[surface]` from a texture `.cfg` (unindented keyword lines only). `texture_wetness` is the one rule: a texture takes the global wetness only with `[moisture]`, and is dry otherwise.
* **Model materials.** The model loader reads the `<texture>.cfg` next to each texture it loads (`model/moisture.rs`, once per texture name) and records `[moisture]` on the material note. The wet pass (`reflections::apply_wet`) gives each noted opaque material `material_wetness(moisture, w)`: darker and smoother only for `[moisture]` textures, the original colour and roughness otherwise (and when the setting is off). Vehicles use the same loader, so they follow the same rule (no on-screen check yet).
* **Setting.** *Wet and snowy surfaces* is two switches: `graphics.weather_wet_ground` (Ground) and `graphics.weather_wet_objects` (All, default off). Objects are wet only while the ground setting is on, so Off and Ground leave them dry. The wet pass also still runs under `OPTS_REFLECT=wet`, which now also follows the moisture rule (before, it wetted every opaque material).
* **Snow variable.** `snow_visible` is a host value of scenery scripts (`HostVar::Snow`, `scenery_runtime/clock.rs`): 1 while the session's weather is snow (`PrecipType` 2). ❓ The stock meaning is not documented; taking snowing weather as snow cover is OPTS's rule. 
* **Seasons.** `winterhalbjahr` is 1 from October to March and `sommerhalbjahr` is its complement (`season.rs`; ❓ an OPTS rule, the stock season script also reads temperature and is not mirrored). The `WinterSnow` / `WinterSnowfall` texture variants are looked up ahead of the base folders while the session has snow (`season::variant_folders`, applied in `ContentLoader::texture`); each texture the loader reads is recorded with its file under both cover states (`model/season_refresh.rs`), and when the cover changes the other file is decoded into the same image asset, so loaded scenery follows the change (OPTS-016). Limit: the derived copies made for blended or alpha-stripped materials (`opaque_variant`, the composed transmap) are not refreshed and keep the state they were made in.
* **Vehicles (M-0121, `reflections/vehicle_wet.rs`).** Two parameters. The *paint* takes the `[moisture]` rule of its texture, as scenery does. The *tyres* take `TYRE_WET_SHARE` (0.5) of the global wetness whatever their flags, because a tyre is wet from the road. A part is a tyre when its texture name has a word starting with `reif`, `tyre`, `tire` or `rubber`; the loader sets `ContentCache::vehicle_part` for vehicle segments only, so scenery never takes the tyre share. Trains use the same segment loader. Gated by the same wet-objects setting (Off and Ground leave vehicles dry). ❓ Assumed, not sourced: no OMSI file marks a tyre, so the name rule and the 0.5 share are design values. `vehicle.surface wet` is still stored and reported only; it does not drive the paint.
* **Open.** The on-screen A/B evidence for vehicles (not attempted). ❓ What `[puddles]` means on non-ground objects is unknown; the flag is parsed, not used. See [M-0121](../roadmap/phase-12/M-0121.md).

## Headless check

`cargo run -p opts-game --example weather_probe -- <dir> [preset…]` renders a small scene (layered ground, boxes) off-screen under each preset (with `OMSI_PATH`: the install's presets and cloud textures) and writes PNGs: fog, cloud disc, rain streaks, snow flakes, wet ground and puddles, snow cover. It does not include the sky dome (the fogged sky texture is in `sky.rs`).

## 7. Script variables

The names named by [predefined variables](../formats/text/vehicles/predefined-variables.md):
`Weather_Temperature` (°C), `Weather_AbsHum` (g/m³), `PrecipType` (0 none, 1 rain, 2 snow, the
`.owt` coding ❓: the vehicle-input table assumed 0 rain/1 snow), `PrecipRate` (0…1 = intensity/255,
0 without precipitation). They reach scenery scripts (`SceneryClock` → `HostValues`), player vehicle
scripts (system and local variables) and the AI variable tables. **Wind, pressure and the fog
visibility have no documented variable name**; they are available to Rust code
(`SessionEnvironment::conditions()`, `SceneryClock`) and no script variable is invented.

## 8. Control protocol

`sim.set_time --weather <id>` accepts any listed preset id, slug, case-insensitive name or a word
of it, plus the old built-in ids. `sim.get` in a drive adds `weather_presets` (the ids available).
`sim.set_time` rejects an unknown name and lists the ids in the error.

## 9. Deviations from OMSI (as far as known) and not done

* Ground fog is a camera-height approximation of a layer (§5a): no per-fragment height (a tall object in the layer is fogged by its distance only), no volumetric fog, no light rays (System 6 *Lighting* owns those). The layer thickness is an estimate ❓.
* No cloud shadows, no lightning, no rain on windows (`Rain_Window_*` variables stay unset), no
  splash/ripple effects, no puddle reflections beyond the existing shader, no snow on objects.
* *Live weather* (ICAO lookup) stays the registered not-yet place `wizard.live-weather`.
* Scenario `.osn.owt` files are parsed (they have the same grammar) but not yet used: OPTS does not
  load `.osn` scenarios.
* Wind affects clouds and precipitation only (no vehicle forces, no sound, no vegetation).


## Rain and snow intensity, puddles on roads (2026-10-23)

* **Intensity settings.** `graphics.rain_intensity` and `graphics.snow_intensity` (0–200 %, default 100) scale what the weather says: the rate of the drops or flakes drawn (`WeatherEffects::scaled`), and the surfaces (`surface_state_for`): rain scales the wetness and the puddle coverage, snow the cover of ground and roads. 0 keeps that kind of precipitation away, 200 is a downpour. They apply at once.
* **Puddles on splines.** The terrain has its puddles in the ground shader; roads, pavements and parking bays are plain materials, which only got darker and smoother. `in_game/weather/puddles.rs` lays flat, irregular water patches on them around the camera: up to 80 at full coverage and wetness, placed where the ground index has a road, level across the patch (±2 cm), 4–55 m from the camera, removed beyond 75 m. The water has roughness 0.03, reflectance 0.9 (the sky cube is reflected at grazing angles) and a pale sky-grey glow that follows the cloud brightness, so it is grey under cloud and bluer in clear weather.
* **Scenery objects** get the wet look of their materials from `reflections::Wetness` (darker, smoother) as before; puddles lie on the ground they stand on, not on the objects.

## 10. Grip, visibility and AI (M-0117, spec)

Implemented in `opts-sim::surface_grip` (friction model, no engine dependency), `opts-sim` `VehicleSimulation::road_friction` (the tyre friction limit; the dry value is `ROAD_FRICTION` = 0.85) and `opts-traffic::weather` (AI driver parameters). The game writes the coefficient into the player's vehicle each frame (`in_game::weather::grip::drive_road_grip`, rate limited), feeds the AI world the same grip factor and the session's fog visibility (`AiWeather::sync_traffic`), and the HUD alert slot shows a warning below `g = 0.8` and below 100 m visibility (`hud::alerts::weather`). The exhaust plume is drawn for the player's vehicle and the 4 nearest vehicles with an exhaust outlet (`opts-exhaust`, M-0117; rate from `opts_sim::exhaust::puff_rate_per_s` with the throttle as load, AI vehicles at a load of 0.3, faded to zero from 25 m to 100 m from the camera; cap `graphics.exhaust_particles` shared by all, off with `graphics.exhaust`); the outlet is the model's `[smoke]` emitter, with the fallback where a model has none, and the on-screen checks are not done yet (see the milestone).

**Coefficients** (tyre-road friction, μ; each ±0.1 ❓, from handbook ranges for tyres on asphalt, wet asphalt, packed snow and ice; to be checked against a source before a release):

| Surface | μ | Stopping distance from 50 km/h against dry |
| :--- | :--- | :--- |
| Dry asphalt (`ROAD_FRICTION`) | 0.85 | 1.0 |
| Wet asphalt (`MU_WET`) | 0.55 | about 1.55 |
| Packed snow (`MU_SNOW`) | 0.25 | about 3.4 |
| Ice (`MU_ICE`) | 0.10 | about 8.5 |

**Mapping:** `wet = lerp(dry, wet, wetness)`, `snowy = lerp(wet, snow, snow_cover)`, `μ = lerp(snowy, ice, ice)`, each input clamped to 0..=1. Wetness is the `Wetness` resource, snow cover from `[groundwet]`. The grip follows the target at most 0.5 per second (`approach`), so a change from dry to snow takes 1.2 s.

**AI** (`opts-traffic::weather`): with grip factor `g = μ / 0.85` (clamped to ≥ 0.05): desired speed × √g, lane-limit speed factor × √g, `max_accel`, `comfort_decel`, `max_decel` and `lat_accel` × g, time headway ÷ √g. The traffic world applies this to every driver's acceleration and speed cap (`TrafficWorld::set_weather`). Fog: headway × `clamp(300 m / visibility, 1, 3)`. Below 100 m visibility the HUD hint is due (`is_low_visibility`).

**Deviations from the milestone text:** the grip factor for AI is a scaling rule, not a fitted model; the braking test uses the sim's brake limit, not measured data.
