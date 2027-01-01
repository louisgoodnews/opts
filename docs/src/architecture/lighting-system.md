# Lighting System (System 6: sun, moon, light rooms, god rays)

| Metadata | Value |
| :--- | :--- |
| **Status** | 🟡 Draft: design from measurements (Phase B, 2026-10-17). **Implemented: the quality-mode settings, the ladder state and the governor (section 9); the moon with phase and light, the shadow carrier, the weather attenuation function and the sun/moon god rays (sections 5.8 and 6.6)**; cones and light rooms are not |
| **Branch** | `agent/lighting-content` (docs only; content probes were throwaway scripts) |
| **Code today** | `opts_bevy::environment` (sun position, `SessionEnvironment`), `opts_game::in_game::{sky,world}` (`SunLight`, discs, fallback light), `opts_bevy::scenery_runtime::{lights,maplights,effects,spawn}`, `opts_bevy::{vehicle,vehicle_glow,vehicle_lights}`, `opts_game::look` |
| **Related** | [Session environment](session-environment.md), [Scenery runtime](scenery-runtime.md), [Systems report §9](../meta/berlin-spandau-systems-2026-10-17.md#9-round-3-lighting-cones-and-volumetrics-2026-10-17-branch-fixmap-and-lighting-systems), [`envir.cfg`](../formats/text/environment.md), [`.sco`](../formats/text/sco.md), [`model.cfg`](../formats/text/vehicles/model_cfg.md), [Reflections research](reflections-research.md) |
| **Last Updated** | 2026-10-17 (step 3: moon and god rays) |

Evidence tags: ✅ measured on the installed content or read in the Bevy 0.20.0 source (file and line given), ❓ open, 📚 community wiki (see the format pages). Counts come from throwaway scans of the installed OMSI 2 files (text and config only, ADR-0002); the scripts are not kept.

## 1. Goals and non-goals

Goals:

1. A lighting model in which every light the content declares has one owner, one Bevy entity kind, one cost class and one switch (section 3).
2. Night that reads like OMSI's: dark ambient (the installation's `envir.cfg` is near-black at night), street lamps, vehicle lights, and in OPTS only, moonlight with a real phase and direction.
3. Sun (and optionally moon and player headlight) light shafts through Bevy's `VolumetricFog`, within a fixed GPU budget and with a fallback ladder (section 9).
4. Interior versus exterior light handled by the cheapest mechanism that the measurements justify (section 4). The measurements say that most of what the brief calls "light rooms" is not needed, and that Bevy's `RenderLayers` cannot do the rest.

Non-goals: lantern and AI-vehicle cones (a separate cone technique, see [Systems report §9](../meta/berlin-spandau-systems-2026-10-17.md)), weather rendering (the weather agent: fog, clouds, precipitation), Bevy's physical `Atmosphere` (the sky stays the installation's textures).

## 2. What the content says (measurements)

### 2.1 Vehicle lights (3,568 `model*.cfg`, 2026-10-17)

| Keyword | Uses | cfgs | Measured |
| :--- | ---: | ---: | :--- |
| `[interiorlight]` | 6,174 | 829 | range min 0, **median 1.14 m**, max 8.1; 1.0 m ×1,521, 2.0 m ×1,305, 1.5 m ×575, 0.85 m ×464; only 211 above 2.5 m and 82 at 5 m or more (all one pack's under-deck lights). Colour `205 200 175` ×2,657 (43 %), white ×860. Height z median 2.75 m, x median 0; 6,019 of 6,022 (files with an exterior reference) have \|x\| ≤ 1.4 m. 124 distinct variables, led by `lights_beleuchtung_unterdeck` 1,634, `…_oberdeck` 1,182, `lights_fahrerlicht` 333, `…_untenrechts` 259, `door_light_1` 224; 5,375 (87 %) have interior-style names, 737 are driver/cockpit lights |
| `[spotlight]` | 2,206 | 662 | range 500 m ×411, 100 m ×348, 450 m ×325, 200 m ×198; cones 30/70 ×1,228, 30/80 ×451, 20/80 ×175 |
| `[light_enh_2]` | 32,218 | 1,557 | 1,192 (3.7 %) are bound to interior-style variables (`licht_innenraum_1` 308, `lights_fahrerlicht` 135, `door_light_*`); the rest are `lights_stand` 6,302, indicators 4,765, `ai_light` 2,313 and similar exterior lamps |
| `[light_enh]` | 1,091 | 233 | legacy indicators |
| `[matl_lightmap]` / `[matl_nightmap]` | 124,782 / 76,003 | 937 / 973 | emissive saloon and dashboard textures; `lights_beleuchtung_unterdeck` alone drives 4,398 light-map uses |

Consequences:

* An interior light is a **small, local** light: half of them reach 1 to 2 m, only 296 (4.8 %) are long enough to reach the ground (range at least their height), and 4,227 (68 %) reach through an assumed 1.27 m half-width side wall (most are door and wall lights near the side). The leak outside is therefore at most about 1 m past the hull. The docs' earlier "corpus values 0.25–1" is corrected ([model.cfg](../formats/text/vehicles/model_cfg.md)).
* The vehicle's own interior is lit twice in OMSI terms: by these lights and by emissive light maps driven by the same variables. OPTS can show the saloon lit from afar through the light maps alone.
* Docs 📚: only the player vehicle's interior lights count, at most four of them light moving passengers. Per-cfg counts are higher (median 6, maximum 24; 639 cfgs have more than four), so "four" is a per-passenger limit, not a per-vehicle one ❓.

### 2.2 Scenery (55,721 `.sco`, and the 29,450 `[object]` records of the Berlin-Spandau tiles)

| Keyword | `.sco` files | Placed in Berlin-Spandau |
| :--- | ---: | ---: |
| `[maplight]` | 917 | 1,607 |
| `[nomaplighting]` | **688** | **1,588** |
| both | **654** (95 % of `[nomaplighting]`, 71 % of `[maplight]`) | **1,587** (99 % of `[maplight]` placements) |
| `[LightMapMapping]` | 9,413 (7,164 with `[surface]`) | 246 |
| `[matl_lightmap]` / `[matl_nightmap]` | 456 / 291 | 73 / 267 |
| `[NightMapMode]` | 13,582 (values 0: 6,036, 2: 4,966, 1: 1,693, 3: 771, 4: 88) | 3,148 |
| `[light_enh_2]` | 1,595 | 1,938 |

* **`[nomaplighting]` marks objects that carry their own `[maplight]`: street lamps, neon and sodium lamps, tunnel lamps, bus shelters with their own light.** 654 of 688 files have a `[maplight]`, 594 have `[light_enh_2]`, 558 have `[shadow]`; by name 381 are lamps, 170 road furniture, 24 buildings, 9 bus stops, 3 tunnel objects. Berlin-Spandau's top placements are `neonlight_M_whip_S` 197, `neonlight_L_whip_L` 184, `strlt_gwg_snowb_single` 148, `neonlight_L_bend_L` 105, `neonlight_S_break_S` 94, and the bus shelter `hst_wartehaus_alt01` 73 (its own maplight sits inside it: `0 0 2`, warm `0.5 0.4 0.3`, radius 2 m). Reading: **an object is not lit by map lights (so a lamp does not light its own housing)**, not "a room that is shielded from outdoor lights". It does not correlate with interiors, tunnels or buildings (14 of 688 have `[LightMapMapping]`).
* **`[LightMapMapping]` is the tile's baked terrain light map, not a room**: each tile has a 256 × 256 `*.map.LM.bmp` (10,546 files, [tiles.md](../formats/map/tiles.md)); 76 % of the objects that use it are `[surface]` (road ribbons that take the tile's shading). 16 files combine it with `[matl_lightmap]`.
* **`[matl_lightmap]` / `[matl_nightmap]` are lit windows**: by name 106 / 53 are bus stops and shelters, 38 / 38 buildings, 137 `[matl_lightmap]` are signs and signals.
* `[maplight]` values (1,436 lights): radius at full intensity median 3.5 m (0 to 30), z median 6.0 m, colours `1.0 0.8 0.5` ×350, `0.9 0.9 1.0` ×267, `0.8 0.8 0.9` ×186.
* No scenery object in the installation declares an "inside" volume. Tunnels (198 by name) have 7 `[maplight]`, 8 `[light_enh_2]` and 19 `[LightMapMapping]`; stations, shelters and halls behave like other buildings.

### 2.3 What OMSI's own documentation says (docs search)

[`sco.md`](../formats/text/sco.md): `[maplight]` "illuminates the **map**" (inverse-square falloff after the radius at full intensity); `[nomaplighting]` "Object is not lit by map lights"; `[LightMapMapping]` "the tile's light map affects the object's textures and illuminates the object". [`model_cfg.md`](../formats/text/vehicles/model_cfg.md): interior lights "shine through objects (no shadows)", "only the player vehicle's interior lights count". Whether OMSI's map lights also light vehicles ❓ is not documented and not measurable from content (needs an OMSI experiment, [pending verification](pending-omsi-verification.md)).

## 3. The six lights

| # | Light | Data | Bevy entity | Shadows | Layer | Count / cost class | Owner file (today → change) |
| ---: | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | **Sun** | `envir.cfg` `[lightcolor_A]` (direct), elevation from `SessionEnvironment` | 1 `DirectionalLight` (`SunLight`), shadow cascades 4 × 2048² (Bevy defaults: first bound 10 m, maximum 150 m) | yes while it dominates | 0 | 1; the one expensive light | `in_game/sky.rs` (`update_sky`); hidden below about −2° |
| 2 | **Moon** | date and time (section 5), phase | 1 `DirectionalLight` (`MoonLight`), new | **only when it is the dominant light** (section 5.4) | 0 | 1 | new `in_game/moon.rs`; `opts_bevy::moon` for the model |
| 3 | **Map lights** | `[maplight]` | pool of 48 shadowless `PointLight` | no | 0 | 48 pooled, nearest 200 m | `scenery_runtime/maplights.rs` |
| 4 | **Object lights and glows** | `[light_enh]`, `[light_enh_2]`, light maps | glow sprites, **no light source** | no | 0 | thousands, sprite cost | `scenery_runtime/{lights,effects}.rs` |
| 5 | **Vehicle lights** | `[spotlight]`, `[light_enh_2]` (headlights, brake, indicators) | player: `SpotLight` per `[spotlight]`, shadow maps on; AI/parked: glow sprites plus a pool of 6 shadowless `SpotLight` | player yes, pool no | 0 | ≤ 2 shadowed + 6 pooled | `vehicle.rs`, `vehicle_glow.rs`, `vehicle_lights.rs` |
| 6 | **Interior lights** | `[interiorlight]` | player vehicle only: `PointLight` per entry (up to 24), no shadows. AI and parked vehicles: none (emissive light maps only) | no | **1** | ≤ 24, only for the player vehicle | `vehicle.rs::spawn_interior_light_child` |

Light units are the game's, not physical: sun peak 20,000 lx (`SUN_ILLUMINANCE`, about one fifth of real sunlight), map-light "full" 10,000 lx, Bevy's default `Exposure` is EV100 9.7 (`bevy_camera-0.20.0/src/camera.rs:264`). Physical night values (a full moon is 0.27 lx, a street lamp 15 lx) are invisible at this exposure, so moon and lamps use compressed game values (section 5.3).

## 4. Light rooms and the layer convention

### 4.1 What Bevy 0.20 does with `RenderLayers` on lights (verified)

The brief assumed that a light only affects meshes that share a layer with it. That is **not** what Bevy does:

| Question | Answer | Source |
| :--- | :--- | :--- |
| Does a light's layer filter which meshes it **shades**? | **No.** The forward shader loops over the clustered lights of the fragment's cluster and tests only the mesh's shadow-receiver bit and the light's shadow flags, never a layer. There is no per-mesh light mask in the PBR shader. | `bevy_pbr-0.20.0/src/render/pbr_functions.wesl:463-482` (loop), `render/mesh_types.wesl:74-80` (the only mesh flags) |
| Does it filter which **views** the light is in? | Yes, in both clustering modes. **CPU clustering:** a point or spot light enters a view's clusters only if the view's layers intersect the light's (`assign.rs:491`), and only lights with a `ViewVisibility` are collected. **GPU clustering** (on whenever the adapter has compute shaders; the RTX 3060 log says "GPU clustering is supported"): every extracted light goes into one global table with **no layer test**, but `extract_lights` extracts only lights with `ViewVisibility`, and `check_visibility` sets that only when some active view's layers intersect the light's. So a layer-1 light is out of every view's lighting unless a camera with layer 1 sees it (verified 2026-10-17, implementation notes in 4.8; regression test `light_rooms::tests::a_cabin_light_is_view_visible_only_to_a_camera_with_the_cabin_layer`). | `bevy_light-0.20.0/src/cluster/assign.rs:191,491`, `bevy_pbr-0.20.0/src/render/light.rs:482,614` (the `view_visibility` early-outs), `bevy_pbr-0.20.0/src/cluster/gpu.rs` (no layer test) |
| Does it filter which meshes **cast shadows** for it? | Yes: for directional (`lib.rs:406,436-437`), point (`lib.rs:588,610-611`) and spot lights (`lib.rs:679,702-703`) a mesh is a caster only if its layers intersect the light's. | `bevy_light-0.20.0/src/lib.rs` |
| Do layers change the **number of shadow cascades** allocated? | Yes: per view, only directional lights with `shadow_maps_enabled` whose layers intersect the camera's count. | `bevy_pbr-0.20.0/src/render/light.rs:1456-1463` |
| Does `RenderLayers` propagate to children? | **No** (unlike `Visibility`). `bevy_app::Propagate<C>` can do it, but `HierarchyPropagatePlugin::<RenderLayers>` is not registered by any Bevy plugin; the game must add it. | `bevy_app-0.20.0/src/propagate.rs:44,77`; grep of `bevy_camera`, `bevy_render`, `bevy_internal` finds no registration |
| An entity without `RenderLayers`? | Layer 0; a camera without it renders layer 0 only. An empty `RenderLayers` is invisible. | `bevy_camera-0.20.0/src/visibility/render_layers.rs:5,45-50,115-135` |

So layers are **a per-view light selector and a per-light shadow-caster selector**, not a per-mesh light mask. Interior and exterior meshes in the same view are lit by every light of that view.

### 4.2 Why that is acceptable for the content

* **Vehicles.** An interior point light is small (median 1.14 m) and sits inside a hull whose outer faces point away from it, so even without shadows it lights the outer skin not at all (the dot product of the outward normal and the direction to the light is negative) and only things within about 1 m of the side. 95 % cannot reach the ground. OMSI itself uses no shadows for them. No layer separation is needed for correctness.
* **Map lights.** OMSI map lights are unshadowed too, and the content has no interior volumes (section 2.2), so a lamp in a shelter and a lamp over a bus are the same kind of light. The one visible failure is a street lamp directly above the player's vehicle lighting the saloon through the roof. That is handled on the CPU (4.5), not with layers.
* **Buildings.** OMSI buildings have no modelled interiors (no `[interiorlight]` for scenery exists; windows are `[matl_lightmap]` / `[matl_nightmap]` emissive). Nothing to separate.

### 4.3 The convention

| Layer | Name | Holds | Camera includes it |
| ---: | :--- | :--- | :--- |
| **0** | `WORLD` (Bevy default; no component needed) | everything: terrain, scenery, vehicle meshes (outside and inside), sky dome, sun and moon discs, sun and moon lights, the map-light pool, glows, headlight pools, AI lights | always |
| **1** | `CABIN` | **lights only**: the `PointLight`s of the player vehicle's `[interiorlight]` (and later a cab dome light). No meshes. | the main camera **while a vehicle interior view is active** (driver, passenger or cockpit view) or while it is within 12 m of the player vehicle (15 m to leave, hysteresis); never mirror, minimap, benchmark-capture or reflection cameras |
| 2 | reserved | a second camera pass for the interior ("viewmodel" pattern), only if section 4.4 option C is ever needed | – |
| 3 and up | free | tools (editor previews) | – |

Rules:

1. A light's layers are chosen by its **owner kind**, never by its position: interior lights `RenderLayers::layer(1)`, everything else default. `ScriptLight` gets a `cabin: bool` (or the spawn function inserts the component).
2. The camera's layers are set by one system `camera_light_layers_system` (new, in `opts_game::in_game::camera` or `opts_bevy::camera`): `{0}` or `{0,1}` from the active `VehicleCameraMode` and the distance to the player vehicle. A camera without the component renders `{0}`.
3. Shadow casting is untouched: interior lights have `shadow_maps_enabled: false`.
4. The player vehicle's lights and meshes live under the vehicle root; the interior lights are the only entities that need the layer, so **no propagation plugin is needed** for v1 (set the component at spawn). If meshes ever need it, register `HierarchyPropagatePlugin::<RenderLayers>` in `PostUpdate`.
5. AI, parked and static vehicles get **no interior lights** (✅ already so: only `opts_bevy::spawn_vehicle_model` in `load_player_vehicle` creates them; `omsi_world/tile.rs` and `traffic.rs` spawn glows only). Their saloon lighting is the emissive light map.

**What the layer buys (measured by reading the source, to be confirmed by the benchmark):** with the camera outside the vehicle, the up-to-24 interior point lights are not in the view's clusters (no per-fragment loop cost, no cluster assignment); mirror and minimap cameras never pay for them; the interior and the exterior look is unchanged. It costs nothing to change, because it is one component on the lights and one component on the camera.

### 4.4 Real light separation: options considered

| Option | What it does | Verdict |
| :--- | :--- | :--- |
| A. **Range and normals** (current) | rely on small ranges and unshadowed hulls, as OMSI does | **chosen**; see 4.2 |
| B. **CPU light selection** | choose and scale lights by where the camera is (4.5) | **chosen** for the lamp-over-the-bus case |
| C. **Second camera for the interior** (layer 2, `ClearColorConfig::None`, depth cleared) | interior meshes with cabin lights drawn over the world; window openings show the world | possible for first-person views only; doubles MSAA targets, cluster assignment and culling for one view, breaks every `With<Camera3d>` query that assumes one camera ([reflections research](reflections-research.md)), needs the sun duplicated on layer 2 (a second shadow map). Not worth it unless B proves insufficient ❓ |
| D. **Forked PBR shading with a light mask** | per-material light mask in a custom `ExtendedMaterial` | rejected: copies `apply_pbr_lighting`, breaks on every Bevy upgrade |

### 4.5 CPU rules that replace "rooms"

1. **Lamp above the player vehicle.** While the camera is in an interior view, `choose_nearest` in `maplights.rs` skips lamps whose position lies inside the player vehicle's footprint prism (horizontal bounding box grown by 1 m, from the roof height up). Lamps beside the vehicle still light through windows, as they should. Setting: `MapLightSettings::exclude_over_vehicle: bool` (default on).
2. **Interior views dim map lights.** `interior_view_scale` (default 0.5 ❓) multiplies the pool intensity while an interior view is active, so a lamp outside does not out-shine the cabin light. Tune on screenshots.
3. **Sun through windows needs nothing**: the sun has shadow maps and the vehicle interior meshes receive them.

### 4.6 `[nomaplighting]` handling

Meaning (measured, 2.2): the object is not lit by map lights: a lamp does not light its own housing. Bevy has no per-mesh light mask (4.1), so the mapping is not a layer. Plan:

1. **v1: store, do not act.** `SceneryObject::no_map_lighting` is already parsed. The spawn code adds a marker `NoMapLighting` to the parts of such objects (`scenery_runtime/spawn.rs`), so tools and tests can count them (1,588 in Berlin-Spandau).
2. **Look first.** The window that is under test (graphics agent) checks whether a lamp's own housing is blown out by its pooled point light: the housing's outer faces point away from the light, only faces facing it (reflector underside) can burn. If not visible, v1 stays as it is.
3. **v2 if blown out: night material swap (recommended).** While `SceneryClock::night`, parts with `NoMapLighting` get a shared cached `StandardMaterial` copy with `unlit: true` and `base_color` scaled by the night surface level (the ambient colour times a tunable factor ❓); day restores the original handle. One shared copy per original material keeps batching ([instancing research](instancing-research.md)). Files: `scenery_runtime/{spawn,effects,maplights}.rs`.
4. **Alternatives**: hemisphere `SpotLight` instead of a `PointLight` for lamps with a downward `[light_enh_2]` (the housing is behind the cone; cost as a point light without shadows); a forked shader (rejected, 4.4 D).
5. Docs: [sco.md](../formats/text/sco.md) row corrected with the census.

### 4.8 Implemented (2026-10-17, `agent/lighting-cones-rooms`)

`opts_bevy::light_rooms` (plugin `LightRoomsPlugin`, part of `OptsAssetPlugin`):

* **Layers.** `spawn_vehicle_model` puts every `[interiorlight]` `PointLight` on `RenderLayers::layer(1)` (`CABIN_LAYER`). `camera_light_layers_system` keeps the `MainCamera`'s `RenderLayers` explicitly at `{0}` or `{0, 1}` (`camera_layers`); it never touches another camera, so the reflection prototype's mirror camera (no `MainCamera`, no component = layer 0) never includes layer 1. The camera is on `{0, 1}` in an interior view (`CameraState` cockpit or passenger, or a `VehicleCameraRig` in `InteriorCockpit`), or within 12 m of the player vehicle (15 m to leave; `cabin_layer_wanted`). The distance is to the vehicle's bounding box (`VehicleFootprint`, computed once from the mesh `Aabb`s of the player vehicle by `vehicle_footprint_system`), or to its origin before that exists. Giving the camera `RenderLayers` does not hide existing scenery: entities without the component are on layer 0 and a camera on `{0, 1}` intersects it (the same test file checks it).
* **CPU rules.** `CabinView { interior_view, cabin_layer }` is published every frame. In an interior view `map_light_pool_system` skips lamps that hang over the player vehicle (`over_vehicle`: inside the footprint grown by 1 m, at or above the roof; `MapLightSettings::exclude_over_vehicle`, default on) and scales the pool's intensity by `MapLightSettings::interior_view_scale` (`INTERIOR_VIEW_SCALE` = 0.5), faded over `fade_s` so the switch of view does not jump.
* **`[nomaplighting]`.** The marker `NoMapLighting` is on the root of every such object (`build_scenery_object` and the map loader's flat path); v1 has no behaviour (4.6).
* **AI and parked vehicles** create no interior lights (verified: only `opts_bevy::spawn_vehicle_model` makes `PointLight`s from `[interiorlight]`; `omsi_world/tile.rs` and `traffic.rs` spawn glows only).

Not done: the units behind the player vehicle's first (`spawn_trailer_chain`) get no `[interiorlight]`s at all today (they are built without that call), so a trailer's cabin lights are neither on layer 1 nor lit; the footprint is computed once, so a vehicle that changes its parts later keeps the first box and only the first unit counts.

### 4.7 Edge cases

| Case | Behaviour |
| :--- | :--- |
| Camera inside the bus, interior lights on, looking through a window | World seen through glass is lit by sun, moon and map lights only; the interior lights add at most 1 m beyond the hull. Interior meshes see all lights. ✅ matches OMSI's "lights shine through objects" |
| Camera in the bus, lamp directly above | Skipped by 4.5 rule 1; other lamps through windows stay |
| Camera outside, night, bus interior lit | Interior point lights are out of the view's clusters beyond 12 m; the saloon still glows through `[matl_lightmap]` / `[matl_nightmap]`; within 12 m the point lights return |
| Mirror and minimap cameras | layers `{0}`: no cabin lights, no cost |
| Reflection capture cameras | must copy the main camera's layers, not default ([reflections.rs](reflections-research.md)) |
| Shelter lamp (`[nomaplighting]` + own `[maplight]`) | lights the road and the shelter's inner faces (unshadowed); its housing is handled by 4.6 |
| Tunnel | no special handling; lamps are map lights; sun shadows darken it |
| Two vehicles close (formation) | only the player vehicle (the one with the camera rig) has cabin lights; trains of several units: all units of the player formation, up to 24 lights each ❓ (count against the budget, section 9) |
| AI vehicle driven by the player after a switch | the new player vehicle is respawned through `load_player_vehicle`, which creates the cabin lights |

## 5. Sun and moon

### 5.1 Conventions (one sun, one moon)

* `opts_bevy::environment::sun_position(hour, day_of_year, latitude)` is the **only** sun formula (declination approximation, `LATITUDE_DEG` 50°, clock time = local solar time). Returned: elevation in degrees, **positive above the horizon, negative below; the horizon is 0**, and azimuth in degrees **clockwise from north** (0 north, 90 east, 180 south). `SessionEnvironment::sun_alt_deg/sun_az_deg` cache it every tick (`derive()`, `environment.rs:538-545`). `sky::sun_position` and `scenery_runtime::solar_altitude_deg` only call it. Direction in Bevy space: `(cos el sin az, sin el, −cos el cos az)` (north is −Z, east +X, `sky.rs::direction`), and the light's transform looks along `−dir`.
* Leftover duplicates to remove: the fallback light's hard-coded table in `world.rs::fallback_lighting` (hour-based pitch and yaw, 900 lx "moonlight") and the moon disc at `−sun_dir` in `update_sky` (an anti-sun is wrong except at full moon). Both read the one environment state in the new design.
* Thresholds: night switch `NIGHT_SUN_ALT_DEG` = 3° (lamps, AI lights, instrument palette); `envir.cfg` twilight −18° to +10° (sky texture blend, light colours).
* Accuracy of the existing sun: within 1.0° elevation of a full solar-position chain (sampled over all months at 6, 12, 18, 22 h; noon values differ by 0.0 to 0.9°). Good enough; the moon is computed relative to a sun from the same chain, so the sun and moon stay consistent with each other.

### 5.2 Moon model (`opts_bevy::moon`, pure functions, no Bevy types)

Input: `CalendarDate`, `seconds_of_day`, latitude. Output `MoonState { elevation_deg, azimuth_deg, elongation_deg, illuminated (0..1), phase_angle_deg, bright_limb_deg }`. The session clock is treated as UT (the map has no longitude; the error is the time-zone offset, at most about 0.5° of lunar motion per hour; documented, not corrected).

1. Julian day `J` from date and time; `T = (J − 2451545.0)/36525`.
2. Moon's ecliptic longitude and latitude from the 13 + 7 principal terms of the lunar series (mean elements `L'`, `D`, `M`, `M'`, `F` as in Meeus ch. 47 low-precision form): longitude terms `+6.288774 sin M'`, `+1.274027 sin(2D−M')`, `+0.658314 sin 2D`, `+0.213618 sin 2M'`, `−0.185116 sin M`, `−0.114332 sin 2F`, `+0.058793 sin(2D−2M')`, `+0.057066 sin(2D−M−M')`, `+0.053322 sin(2D+M')`, `+0.045758 sin(2D−M)`, `−0.040923 sin(M−M')`, `−0.034720 sin D`, `−0.030383 sin(M+M')`; latitude terms `+5.128122 sin F`, `+0.280602 sin(M'+F)`, `+0.277693 sin(M'−F)`, `+0.173237 sin(2D−F)`, `+0.055413 sin(2D−M'+F)`, `+0.046271 sin(2D−M'−F)`, `+0.032573 sin(2D+F)`. Mean elements: `L' = 218.3164477 + 481267.88123421 T`, `D = 297.8501921 + 445267.1114034 T`, `M = 357.5291092 + 35999.0502909 T`, `M' = 134.9633964 + 477198.8675055 T`, `F = 93.2720950 + 483202.0175233 T`.
3. Sun's longitude: `L0 = 280.46646 + 36000.76983 T`, `Ms = 357.52911 + 35999.05029 T`, `λ☉ = L0 + 1.914602 sin Ms + 0.019993 sin 2Ms`.
4. Elongation `ψ = acos(cos β cos(λ☾ − λ☉))`, illuminated fraction `k = (1 − cos ψ)/2`, phase angle `α = 180° − ψ` (0 at full moon). Waxing when `(λ☾ − λ☉) mod 360` is below 180.
5. Equatorial coordinates with obliquity `ε = 23.439291 − 0.0130042 T`; hour angle `H☾ = 15°(hour − 12) + (RA☉ − RA☾)` (this makes the moon relative to the sun exact and inherits only the app's local-solar-time convention); horizontal coordinates with the same formulas as `sun_position`.
6. Parallax (up to 0.95°) and eclipses are not modelled.

**Accuracy** (✅ measured with a Python implementation of exactly these steps against the published times of 11 principal phases, 2000-2025): the model's time of each phase is within **5 minutes** (maximum +4.9 min), i.e. the elongation is right to about 0.04°; illuminated fraction at the reference instants is 0.0000 or 1.0000 (new, full) and 0.5000 (quarters). Position of the moon on the sky: ecliptic longitude within about 0.3° (truncated series), plus parallax up to 0.95° and the time-zone ambiguity; fine for a disc whose artistic size is 7.7° (the real moon is 0.5°). The mean synodic-month alternative (29.530588853 d from the 2000-01-06 18:14 new moon) would be off by up to 16.6 hours (about 0.7 days, a phase error of about 0.1 in illuminated fraction), so it is **not** used.

Unit-test table (reference times are the published UTC times of the principal phases; the test solves for the phase near the reference and asserts the tolerance):

| Phase | Reference (UTC) | Model | Error |
| :--- | :--- | :--- | ---: |
| new | 2000-01-06 18:14 | 18:14 | +0.6 min |
| full (eclipse) | 2000-01-21 04:40 | 04:41 | +1.7 min |
| new | 2024-01-11 11:57 | 11:59 | +2.8 min |
| first quarter | 2024-01-18 03:53 | 03:53 | +0.3 min |
| full | 2024-01-25 17:54 | 17:57 | +3.8 min |
| new (eclipse) | 2024-04-08 18:21 | 18:21 | +0.3 min |
| full | 2024-06-22 01:08 | 01:12 | +4.9 min |
| full | 2022-11-08 11:02 | 11:04 | +2.5 min |
| full | 2025-03-14 06:55 | 06:57 | +2.8 min |
| new | 2025-09-21 19:54 | 19:54 | +0.2 min |
| last quarter | 2024-01-04 03:30 | 03:29 | −0.2 min |

Tolerance in the test: 10 minutes. Additional tests: `k` is 0 at new and 1 at full, `k(t)` waxes for 14.77 days; at new moon the moon's elevation is within about 6° of the sun's (same direction), at full moon the moon is about opposite; sample (2026-10-17, 22:00, latitude 50°): sun −42.5°, moon −4.9° (az 235°), illuminated 0.43 (waxing, near first quarter on 2026-10-18); at 18:00 the moon stands 13.6° high at azimuth 186°.

### 5.3 Moonlight (`MoonLight`, `DirectionalLight`)

* Direction from the model. Colour constant `MOON_COLOR` (0.72, 0.80, 1.00) (blue-shifted perception; `envir.cfg` has no moon at all, so this is **an OPTS addition, not OMSI behaviour** ❓).
* Illuminance in game units: `E = MOON_PEAK × f(α) × h(el) × w(sun) × weather.moon`
  * `MOON_PEAK` = 900 lx (the value the fallback light already used for night, unverified in the sky path ❓; the physical ratio full moon to sun is 1 : 400,000, which would be invisible).
  * `f(α) = (10^(−0.4 (0.026 α + 4·10⁻⁹ α⁴)))^γ` (Allen's lunar phase function: 1 at full, 0.23 at 60°, 0.09 at 90°, 0.026 at 120°) with `γ = 0.5` as a perceptual compression, so a half moon gives 0.30 of full instead of 0.09 ❓ (tunable `MOON_PHASE_GAMMA`).
  * `h(el) = smoothstep(−1°, 8°, el) × (0.4 + 0.6 sin el)` (below the horizon none; low moon is dimmer by extinction).
  * `w(sun) = 1 − smoothstep(−4°, 6°, sun elevation)`: the moon does not add light in daylight.
* The ambient at night stays `envir.cfg` (B and C are near-black: `5 5 10` and `2 2 5` at the nadir, `10 10 20` and `15 15 25` at −18°). The moon is the only directional light at night because `lightcolor_A` is black from the nadir to −18° (`update_sky` clamps it to 0.001): today **no light** shines at night in the sky path (the 900 lx moonlight exists only in the fallback light).
* Hidden (`Visibility::Hidden`) when `E < 1 lx`: a hidden directional light is not extracted for shadow work (`bevy_light-0.20.0/src/lib.rs:401` clears its visible entities when it has no `ViewVisibility`).

### 5.4 Which light carries shadows

At most one directional light has `shadow_maps_enabled` at a time (a second one would double the shadow pass: 4 cascades × 2048² depth, about 64 MB and four extra caster passes, `light.rs:1440-1470`). Selection (system `shadow_carrier_system`, hysteresis 15 %):

* `score = illuminance × step(elevation > 0)` for sun and moon; the larger score carries the shadows; ties and the first frame prefer the sun.
* Expected hand-over: sun `lightcolor_A` falls to black at −18°; against a full moon at 900 lx the moon wins near −16°; with a new moon nothing carries shadows after −18° (both hidden or near zero).
* The non-carrier keeps lighting without shadows for one second (cross-fade of illuminance over 1 s) so the swap is not a pop.
* Shafts at night: `VolumetricLight` goes on the **carrier only** (the shader requires a shadow-enabled light, `light.rs:1781-1787`), so moon shafts exist only while the moon carries the shadows.

### 5.5 Moon disc and phase

`MoonDisc` stays a billboard quad at `dome − 10 m`. `Texture/mond.bmp` is 128 × 128, 24 bit, a full-moon photograph on a **light background without alpha** (corner pixel 213,213,213, no near-black pixels), while `sky.rs` draws it additively: the quad is probably a bright grey square ❓ (to verify in a window). Replace the material with a small custom `MoonMaterial` (WESL, like the ground material):

1. Uniforms: `phase_angle`, `bright_limb_angle` (rotation of the terminator in the disc plane), `brightness`, `earthshine` (0.03).
2. Fragment: `uv → p ∈ [−1,1]²`, discard outside the circle `|p| ≤ 0.94`, sphere normal `n = (p, √(1−|p|²))`, light direction in the disc frame `L = (sin α cos χ, sin α sin χ, cos α)` with `χ` the bright-limb angle, `lit = smoothstep(−0.03, 0.03, n·L)`, colour `tex × (earthshine + (1 − earthshine) × lit) × brightness`.
3. Additive blending off the sky dome and fog off as today; `NotShadowCaster`/`NotShadowReceiver` stay. No Bevy light is involved (a lit sphere would need the sun lit on a layer, which lights everything, 4.1).
4. Visibility: scale to zero below the horizon as now; fade with daylight (`w(sun)` inverted) so the moon is visible by day faintly.

### 5.6 Interplay with `envir.cfg` and weather

| Quantity | Source | Notes |
| :--- | :--- | :--- |
| sun direct colour and intensity | `lightcolor_A` at the sun elevation × `SUN_ILLUMINANCE` × weather | unchanged; the sun is black below −18° |
| ambient | `lightcolor_C + 0.5 B`, `look` scale | unchanged |
| sky texture blend | `twilight_start_end` (−18 / +10) | unchanged |
| moon | section 5.3 | independent of `envir.cfg`; `w(sun)` uses the same elevation |
| shaft tint | the carrier's colour (orange at sunrise from `lightcolor_A`) | no Bevy `Atmosphere`, so `ATMOSPHERE` shader code stays off (`volumetric_fog.wesl:314`) |

**Weather hook (the one attenuation function).** Today `SessionEnvironment::attenuation()` returns 0.55 for any covered sky and `update_sky` uses it for the sun and the ambient. Replace it by one pure function in `opts_bevy::environment` that the weather agent calls from its own state:

```rust
/// What the sky does to each light, 0..=1 (1 = clear).
pub struct LightAttenuation { pub direct: f32, pub ambient: f32, pub moon: f32, pub shafts: f32 }
pub fn light_attenuation(w: &WeatherSky) -> LightAttenuation
// WeatherSky { cloud_cover: f32 /*0..1*/, visibility_m: f32, precip: PrecipKind, wet: f32 }
```

Rules (initial, tunable): `direct = 1 − 0.45·cover^1.5` (0.55 at full cover, the current value), `ambient = max(direct, 0.8)` (current `att.max(0.8)`), `moon = 1 − 0.65·cover` (cloud blocks moonlight more than it blocks the sun, the moon being the weaker light), `shafts = direct² × clamp(1 − cover, 0.15, 1)` (shafts need gaps; under a solid overcast there is no direct beam). Fog: the weather agent's distance fog and the volumetric haze are tied by the extinction `β = 3.912 / visibility_m` (Koschmieder); the haze used for shafts is `density = max(HAZE_BASE, β × FOG_TO_SHAFT)` with `HAZE_BASE` about 0.002 per metre ❓ (a clear sky has `β` ≈ 10⁻⁴ per metre, far too thin to show a shaft within the 150 m shadow range; the baseline is an artistic haze). `SessionEnvironment::attenuation()` stays as a thin wrapper that returns `direct`, so existing callers do not break. The lighting code only reads `LightAttenuation`; the weather agent only writes `WeatherSky`.

### 5.7 Risks

| Risk | Mitigation |
| :--- | :--- |
| Two `DirectionalLight`s | `MAX_DIRECTIONAL_LIGHTS` is 10 (`light.rs:236`); only one carries shadows (5.4); the shader loop over directional lights costs one extra iteration |
| Shadow memory and passes | only the carrier has shadows; moon off below `E` 1 lx |
| Moon too dark or too bright | `MOON_PEAK`, `MOON_PHASE_GAMMA` tunable in the Environment page debug section; screenshot at three phases |
| `update_sky` refreshes colours every 0.5 s | the moon uses the same cadence, the direction every frame |
| Fallback light path (no `envir.cfg`) | uses the same moon and attenuation functions; the hard-coded table goes |

### 5.8 Implemented (2026-10-17, `agent/lighting-moon-rays`)

Code: `opts_bevy::moon` (pure model and illuminance), `opts_bevy::environment` (`WeatherSky`, `LightAttenuation`, `light_attenuation`, `SessionEnvironment::{moon, light_attenuation}`), `opts_bevy::moon_material` + `shaders/moon_disc.wesl` (`MoonMaterial`), `opts_game::in_game::moon` (`MoonLight`, `update_moon`, `shadow_carrier_system`, `ShadowCarrier`).

* **Model and tests:** exactly as 5.2 (13 + 7 terms, moon relative to the sun). The 11-phase table passes with the 10 minute tolerance; fraction at new/full is within 0.003 of 0/1 (the moon's ecliptic latitude, up to 5°, keeps the fraction a hair off at non-eclipse syzygies) and 0.5 at the quarters. `MoonState` also has `waxing`, `age_days` (from the elongation, not the mean month) and `bright_limb_deg`. The bright limb is computed in the screen frame of an observer looking at the moon with the horizon level (sun and moon unit vectors in east/north/up, projected on the disc plane), so no parallactic angle is needed; `SessionEnvironment::moon()` is refreshed with the sun.
* **Moonlight:** `MOON_PEAK_LX` 900, `MOON_PHASE_GAMMA` 0.5, `h(el) = smoothstep(−1°, 8°) × (0.4 + 0.6 sin el)`, `w(sun) = 1 − smoothstep(−4°, 6°, sun el)` (constants `MOON_FADE_BELOW_DEG`, `MOON_FADE_ABOVE_DEG`, `MOON_SUN_FULL_DEG`, `MOON_SUN_GONE_DEG`), colour `MOON_COLOR` (0.72, 0.80, 1.0), times `LightAttenuation::moon`. **Deviation:** a gate `smoothstep(0, MOON_NEW_FRACTION = 0.02, illuminated fraction)` makes the light exactly 0 at the new moon (Allen's function alone leaves about 15 lx there); the light is also 0 when the moon elevation is not above 0. The entity (`MoonLight`, `LightRole::Moon`) is spawned once a sun light exists (the data-driven `SunLight` or the `FallbackLight`) and updated every frame; ambient is unchanged.
* **One night light:** the fallback light (`world.rs`) lost its hour table and its 900 lx night: it follows the sun's elevation and azimuth (warm below 12°, fading through −4°..+3°) and gives **no direct light at night**; the moon is the night light in both paths.
* **Shadow carrier (5.4):** `choose_carrier(current, sun, moon)` with `CARRIER_HYSTERESIS` 0.15, `MIN_LIGHT_LX` 1; score = illuminance × (elevation above 0). The current carrier is kept until the other beats it by 15 % (or it falls below 0.5 lx); no carrier when neither reaches 1 lx; ties and the first frame prefer the sun. `shadow_carrier_system` sets `shadow_maps_enabled` on exactly the carrier and `Visibility::Hidden` on every light under 1 lx. **Deviation:** no 1 s illuminance cross-fade of the non-carrier (the hand-over happens where one of the two is nearly dark); the sun's shadow configuration is unchanged.
* **Moon disc:** `MoonMaterial` (additive, premultiplied pipeline with alpha 0). The shader cuts a circle (`DISC_RADIUS` 0.94 of the quad half-width, soft rim) so the grey background of `mond.bmp` never shows, shades a sphere with the terminator for `phase_angle` and `bright_limb`, `EARTHSHINE` 0.03. Brightness: `MOON_DISC_DAY_BRIGHTNESS` 0.35 by day rising to 1 at night, times `LightAttenuation::moon`. The quad faces the viewer (its +Z towards the camera, so the back face is not seen and the phase is not mirrored), sits at the model direction on the dome and is scaled to zero below about −2.9°. `MoonMaterialPlugin` is registered with the ground material (windowed runs); headless runs keep the disc without a mesh.
* **Weather hook (5.6):** `light_attenuation(&WeatherSky)`: `direct`/`ambient` from `weather::light_scales_for_cover` (the rule of `light_scales`: 0.55 / 0.8 at full cover, so existing behaviour is unchanged), `moon = 1 − 0.65·cover`, `shafts = direct² × (1 − cover)`. **Deviation:** the design's `clamp(1 − cover, 0.15, 1)` is a plain `1 − cover` so a solid overcast has no beam at all (the test plan asks for 0). `WeatherSky::from_conditions` takes `cloud_cover = effective_cover(c)` (clouds, precipitation and thick fog), `visibility_m`, `precip` and `wet` (reserved, no rule reads it). `SessionEnvironment::attenuation()` is a thin wrapper returning `direct`; `update_sky` reads `light_attenuation()`.

### 5.9 Shadow quality presets (M-0091)

`graphics.shadows` (`auto` by default, `off`, `low`, `medium`, `high`) sets the sun's shadow map:
the cascade count, the texels per cascade and the edge filter (`ShadowFilteringMethod` on the
cameras). Low is 2 cascades of 1024 texels with the hardware 2x2 filter, medium 3 of 2048 and high
4 of 4096, both with the Gaussian filter. `auto` takes `recommended_shadow_quality` from
`opts-hardware`: software rendering gets `off`, a low GPU tier `low`, an unknown or mid tier
`medium` and a high tier `high`. The cascade count follows the shadow distance
(`graphics.shadow_distance`) in `sync_detail_distances`, and the map size and filter are set by
`sync_shadow_quality` (`opts-game/src/settings_registry/live/shadow_quality.rs`). `off` sets
`ShadowSwitch` to false, and the shadow carrier then keeps no light casting shadows. The
before-and-after comparison on three scenes and the cost per preset are not part of this change.

## 6. Sun god rays with `VolumetricFog`

### 6.1 How Bevy 0.20 does it (read from the source)

| Item | Finding | Source |
| :--- | :--- | :--- |
| Components | `VolumetricFog` on the camera (`step_count` default 64, `jitter` 0, `ambient_color` white, `ambient_intensity` 0.1); `VolumetricLight` on the lights; **`FogVolume`** entities (a transformed unit cube) are what is actually drawn. Without a `FogVolume` nothing is rendered. | `bevy_light-0.20.0/src/volumetric.rs:14-17,25-60,74-76`, `bevy_pbr-0.20.0/src/volumetric_fog/render.rs:239-278,282-` |
| Cleanup | If no entity has `VolumetricLight` the extract step removes `VolumetricFog` and the pipelines from the render view and all `FogVolume`s: **removing `VolumetricLight` from the sun costs nothing**. | `render.rs:247-262` |
| Pass | One full-screen ray-march **per fog volume per view**, after the main pass and before post-processing, blended over the main texture; the cost is `pixels × step_count × (volumetric lights + one clustered-lights loop)`. A camera inside the volume draws a full-screen quad; outside, the cube's back faces. | `volumetric_fog/mod.rs:73-110`, `render.rs:282-420`, `volumetric_fog.wesl:113-445` |
| Step length | `step_size = ray_length / step_count`, where the ray runs from the near plane (or the volume entry) to the depth buffer or the volume's far side. **A huge volume therefore means coarse steps**: 64 steps over 4 km are 62 m apart. | `volumetric_fog.wesl:190` |
| Lights | directional lights **with shadow maps** (`DIRECTIONAL_LIGHT_FLAGS_VOLUMETRIC`, set only if `shadow_maps_enabled`, `light.rs:1781-1787`). **Correction to the systems report §9:** Bevy 0.20 also ray-marches **point and spot lights** that have `VolumetricLight` **and shadow maps** (`light.rs:1326-1332`, shader loop `volumetric_fog.wesl:340-445`, cube/spot shadow fetch `:446-520`); the module docs still say directional only (`volumetric_fog/mod.rs:12-16`). Untested here ❓. | as listed |
| Shadow range | outside the cascades' range the shader assumes **no light** (`light_local.w == 0` gives attenuation 0, `volumetric_fog.wesl:290-302`): with the sun's default cascades (maximum 150 m) there are no shafts beyond 150 m. | `bevy_light-0.20.0/src/cascade.rs:142-155` |
| MSAA | supported: the bind-group layout has a multisampled depth variant. | `render.rs:49-56,380` |
| Depth | needs the depth texture as a shader input; Bevy sets `TEXTURE_BINDING` on every `Camera3d`'s depth usage when any `VolumetricFog` exists. **No prepass required.** | `render.rs:701-715` |
| HDR | not required, but without `Hdr` the PBR shaders tonemap **inside the material shader** (`TONEMAP_IN_SHADER`, `bevy_pbr/src/render/mesh.rs:485-489`) and the fog pass then adds untonemapped linear light to an already tonemapped image; colours clip at 1. | as listed |
| Atmosphere | with Bevy's `Atmosphere` the shafts are tinted by the transmittance LUT; OPTS has none. | `volumetric_fog.wesl:314-325` |
| Alpha-blended meshes | the depth buffer holds opaque depth only, so shafts are drawn over blended window glass; blended materials in the shadow pass are alpha-tested (`light.rs:2585-2590`): whether bus windows cast partial shadows ❓ | |

### 6.2 The existing camera and light

* Cameras (status 2026-10-17, steps 1 and 2 of the lighting plan done): the tracking camera (`in_game/vehicle_spawner.rs`, with `VehicleCameraRig`, `IsDefaultUiCamera`) and the free camera carry the marker **`MainCamera`** (`opts_bevy::MainCamera`) next to `Camera3d`. **Rule: every system that means "the player's view" queries `With<MainCamera>`, never `With<Camera3d>`**; auxiliary cameras (the mirror cameras of `opts_bevy::mirrors`, benchmark and offscreen cameras) are plain `Camera3d` and are invisible to those queries. The look system (`look.rs`, `apply_look_to_cameras`) inserts `Tonemapping` and `ColorGrading` on the `MainCamera`, and `settings_registry::live::sync_hdr` keeps **`Hdr`** on it while the setting `graphics.hdr` is on (default on, live). Default `Msaa` (4 samples, `bevy_render-0.20.0/src/view/mod.rs:248-251`) is unchanged, no prepass, no SSAO. Benchmark and test cameras use `Msaa::Off` (`opts-benchmark`).
* HDR consequences (implemented): tonemapping and colour grading now run in the tonemapping pass on the `Rgba16Float` main texture instead of inside the material shader. Geometry is unchanged (measured mean difference 0.02/255); the only difference is the **clear colour**, which used to bypass the tonemapper. `sky.rs` therefore writes `look::hdr_clear_color(tonemapper, display colour)` (exact inverse of `SomewhatBoringDisplayTransform`, inverse Reinhard as an approximation for the LUT tonemappers, identity for `None`; colour grading is not inverted) while HDR is on, and the plain colour while it is off. The sky dome, sun and moon discs are unlit materials that were tonemapped in the shader before and are tonemapped by the camera now, so they need no change; distance fog (weather) is scene-linear and is applied before tonemapping in both modes. Screenshots and recordings read the window surface (8-bit swap chain, `Screenshot::window`) and are unaffected; the UI is drawn after tonemapping on the same camera (`IsDefaultUiCamera`), the menu `Camera2d` stays LDR. **Memory: +50 MB at 1080p with 4x MSAA** (colour target 50 -> 100 MB; 1440p +88, 4K +199); the setting `graphics.hdr` switches it off.
* Sun: `DirectionalLight { shadow_maps_enabled: true }` with default `CascadeShadowConfig` (4 cascades, 0.1 to 150 m, first far bound 10 m, overlap 0.2) and default `DirectionalLightShadowMap` 2048.
* Mirror cameras (`opts_bevy::mirrors`, section 9.3) switch `Camera::is_active`, never `Camera3d`, and never carry `VolumetricFog`.

### 6.3 Integration plan

1. **Camera:** insert `VolumetricFog { step_count: Q.steps, jitter: 0.0, ambient_intensity: 0.0, .. }` on the tracking and free cameras through one system in `look.rs`'s plugin neighbour (`LightShaftPlugin`, new `in_game/light_shafts.rs`), not at spawn, so the quality setting can remove it. `ambient_intensity` 0, because the default 0.1 adds a uniform haze with the volume's extinction over the whole screen.
2. **Fog volume:** one `FogVolume` entity (not `InGameEntity`-leaking; despawned with the session) scaled to a cube of side `2 × shaft_range` (default 200 m, never more than the cascade maximum distance) and **moved to the camera every frame**. The camera is then always inside (cheap quad path). `density_factor` from section 5.6 (`HAZE_BASE` to start), `scattering` 0.3 and `absorption` 0.3 (defaults), `scattering_asymmetry` 0.8 (default; strong forward scattering, shafts show when looking towards the sun), `light_tint` white, `light_intensity` 1.
3. **Light:** `VolumetricLight` on the **shadow carrier** (sun by day, moon by night, 5.4); added and removed by `shadow_carrier_system`, not at spawn.
4. **HDR decision (done, 2026-10-17, see 6.2):** enable `Hdr` on the main camera so tonemapping moves out of the material shader and the fog is added in scene-linear space. The cost is an `Rgba16Float` target (twice the bytes; with 4× MSAA at 1920 × 1080 about 66 MB instead of 33 MB for the colour target) and a changed look pipeline (`Tonemapping` and `ColorGrading` still apply). If the look cannot be kept identical, ship shafts at LDR with a smaller `light_intensity` and accept the clipping ❓.
5. **Shadow quality:** the shafts reuse the sun's shadow maps. Cascades are fitted to the **view frustum** (`minimum_distance` to `maximum_distance`); if the benchmark shows shafts need a longer reach, raise `maximum_distance` for the sun only while shafts are on (cost: lower shadow resolution near the camera) or add a coarser second cascade set ❓.
6. **Settings:** `GameSettings::light_shafts: LightShaftQuality` (Off, Low, Medium, High) with `settings_registry` entry, a `--light-shafts` override (not persisted, like `--look`), and a row in the pause *Environment* page (section 8). Default **Medium** until the benchmark decides ❓.

### 6.4 What fails (and how it shows)

| Failure | Why |
| :--- | :--- |
| No shafts at all | no `FogVolume`, or no `VolumetricLight` on a light **with** `shadow_maps_enabled` (silently dropped, `light.rs:1781-1787`), or the camera is outside a small volume that does not cover the view |
| Washed-out grey screen | `ambient_intensity` above 0 or too high a density; LDR clipping |
| Shafts end at 150 m | shadow cascades end there |
| Banding or blocky shafts | a volume far larger than the shadow range with few steps (step = length / steps), or `jitter` 0 without temporal anti-aliasing; use more steps or a smaller volume; `jitter` helps only with TAA (OPTS uses MSAA) |
| Mirror cameras show shafts or cost time | never add `VolumetricFog` to them |
| DLSS or SSR switched on later | those need MSAA off (volumetrics work with either); they change the depth requirements ([reflections research](reflections-research.md)) |

### 6.5 What the benchmark must vary (to forward)

Metric: the GPU time of the `volumetric_lighting` span (Bevy's render diagnostics) and the frame time, 1920 × 1080, RTX 3060 12 GB, night and dusk scenes of Berlin-Spandau, after warm-up, per setting:

1. `step_count` 0 (off), 8, 16, 24, 32, 48, 64 (default).
2. Volume side 100, 200, 400, 1000 m (step length changes; image quality compared at the same time).
3. Camera view: looking into the low sun (most pixels lit), looking away, cockpit view through the windscreen, night with moon carrier, nothing lit (worst for nothing, best for the early out `background_alpha < 0.001`).
4. Density 0.0005, 0.002, 0.01 (high density ends rays earlier; shows the early out).
5. Volumetric lights: sun only; sun plus the player vehicle's two headlight `SpotLight`s with `VolumetricLight` (shadows needed); plus 4 spots; plus 8 spots (cost of the second raymarch loop and spot shadow maps).
6. Sun shadows: cascades 1, 2, 4; `DirectionalLightShadowMap` 1024, 2048, 4096; `maximum_distance` 100, 150, 250 m (cost of shafts is linked to cascade resolution).
7. `Hdr` off and on; MSAA off, 2×, 4× (volumetric cost and total cost).
8. Moon as carrier at night versus no carrier (does a shadow-less night save more than shafts cost).
9. Interior lights: 0, 6, 24 cabin `PointLight`s in the view versus on layer 1 with the camera outside (cluster cost).
10. Map-light pool 48 versus 24 with shafts on.
11. Whether alpha-blended window panes cast shadows and show shafts in the cab ❓.

### 6.6 Implemented (2026-10-17, `agent/lighting-moon-rays`)

`opts_bevy::sun_rays` (`SunRaysPlugin`, `sync_light_shafts` in `SunRaysSet`, after `LightQualitySet` and `EnvironmentSet`); the game registers it with `MoonPlugin` in `InGamePlugin`. The sync is a pure function of `LightQuality`, the lights and the camera, evaluated every frame, and only touches components that differ:

* **Carrier:** the first directional light with a `LightRole` that has `shadow_maps_enabled` and light; the moon only with `LightQuality::night_shafts`. The shadow carrier system (5.8) owns the 15 % hysteresis, so the rays never flicker on a hand-over (a swap moves `VolumetricLight` in two frames).
* **Active** (shafts not `Off`, a carrier, a `MainCamera`): `VolumetricFog { step_count: shafts.steps(), jitter: SHAFT_JITTER 0.5, ambient_intensity: 0 }` on every `MainCamera` (step count changes live), `VolumetricLight` on the carrier only, one `ShaftFogVolume` cube of `SHAFT_VOLUME_SIDE_M` 200 m following the first active `MainCamera` every frame. **Inactive:** all of it removed and the volume despawned (Bevy then skips the pass). Mirror cameras are not `MainCamera` and never get the fog. Works with and without `Hdr`; without it the volume's `light_intensity` is scaled by `LDR_SHAFT_SCALE` 0.6.
* **Haze (Q-LS12):** `haze_density(visibility_m) = min(HAZE_MAX 0.008 (was 0.05: a thick sun-coloured second fog, see [weather §5b](weather.md)), max(HAZE_BASE 0.002, 3.912 / V × FOG_TO_SHAFT 1.0))` per metre as the volume's `density_factor` (Bevy's extinction is `density_factor × 0.6`, so the haze is a little thinner than the distance fog); `scattering_asymmetry` 0.8. `light_intensity = LightAttenuation::shafts × gain × ldr`, gain 1 for the sun and `MOON_SHAFT_GAIN` 4 for the moon ❓ (its light is about 20 times weaker).
* **Not done:** the `shaft_range` decoupled from the cascade distance, a raised `maximum_distance` while shafts are on (Q-LS10), shafts through cabin glass (Q-LS08). The shadow map stays 2048 with the sun's default cascades (150 m).

### 6.7 Retuning after the first live test (2026-10-17)

First values (`HAZE_BASE` 0.002, `g` 0.8, intensity 1) gave a white glare into a low sun (mean luminance 0.71 against 0.55 without shafts). Reading `volumetric_fog.wesl` (`fragment`, ray march loop): every lit step adds

`dL = light.color × phase(g) × scattering × density × step_size × light_intensity × exposure × exp(-density × R × (absorption + scattering))`

where `light.color` already holds the light's illuminance in lx, `exposure` is about 0.001 (EV100 9.7), `R` the volume's bounding radius and `phase` the Henyey-Greenstein function, `(1/4π)(1−g²)/(1+g²−2g cosθ)^1.5`. The sum over the steps is `density × scattering × phase × (light × exposure) × light_intensity × ray length`: **linear in density, in scattering, in gain and in path length** (path ≤ 100 m in the 200 m cube, and nothing beyond the 150 m cascades). Unshadowed ground-level air in front of the sun therefore adds the full term everywhere; the shadow map only removes it where an occluder is in the way, so strong haze looks like a glare and only weak haze lets the occluded rays stand out as shafts.

Numbers (a 100 m lit path, scattering 0.3, sun at about 20 lx-equivalents after exposure): looking straight into the sun `phase` is 3.6 for g 0.8 and 0.61 for g 0.55 (6 times less); at 90° from the sun it is 0.032 for g 0.6 and about 0.04 for g 0.55. The old values added about `100 × 0.002 × 0.3 × 3.6 × 20 ≈ 4.3` linear units into the sun (far above the clip point); the new ones add `100 × 0.0005 × 0.3 × 0.61 × 0.5 × 20 ≈ 0.09` (a low sun is dimmer than 20 after `lightcolor_A`, so less), and at noon looking at the horizon about `100 × 0.0005 × 0.3 × 0.04 × 0.5 × 20 ≈ 0.006`. The moon (900 lx, gain 0.5 × 4) adds about 0.02 at most. These are estimates from the shader maths, **not measurements**; the acceptance numbers (frame mean at most +0.08 into the low sun, +0.03 at noon, moon unchanged ±0.02) are measured live.

Defaults after the first live pass (2026-10-17): `HAZE_BASE` 0.0005, `SHAFT_ASYMMETRY` 0.55, `SHAFT_GAIN` 0.5, `MOON_SHAFT_GAIN` 4: gentle (low sun +0.027 over rays-off). **Raised on user request (2026-10-18) to the current defaults** `HAZE_BASE` 0.0006, `SHAFT_ASYMMETRY` 0.65, `SHAFT_GAIN` 0.9, `MOON_SHAFT_GAIN` 2 (`SHAFT_AMBIENT` 0, absorption and scattering 0.3 unchanged), measured live with screenshots on the RTX 3060 at 1080p: low sun (05:30, looking into the sun) **+0.061** mean luminance over rays-off (budget ≤ +0.08), noon horizon **−0.003** (≤ +0.03), full moon at night **+0.047** (a soft halo; gain 1.5 with haze 0.001 gave +0.119 / +0.135 and was rejected as glare). A view with trees in front of the sun shows the effect only when the sun is in or near the frame. All are fields of the resource `ShaftStyle` and can be changed without a rebuild with `OPTS_SHAFT_TUNE` ([developer switches](../contributing/developer-switches.md)); the effective values are logged once at INFO. Fog still thickens the haze through `haze_density` (`3.912 / visibility`), so a foggy morning shows stronger shafts, scaled down by the weather's `shafts` factor.

## 7. Weather and the Environment UI

* The weather agent supplies `WeatherSky` (section 5.6); the lighting code never reads `Weather/*.owt` itself. The weather agent's distance fog is Bevy `DistanceFog` and is independent of the volumetric haze; both derive from the same visibility `V`.
* Pause *Environment* page (`pause/environment.rs`): add
  * **Light shafts**: Off / Low / Medium / High (the setting, live), with the frame-time governor state shown ("auto reduced to Low");
  * **Moonlight**: On / Off (an OPTS addition, default On);
  * **Night shafts (moon)**: On / Off (default Off until measured).
  Changes go through the settings registry and a live message, not through `EnvironmentChange` (they are display options, not session state). Saves do not store them.
* Control protocol: `sim.get` gains `moon {elevation, azimuth, illuminated, phase_angle}` and `shadow_carrier`; `sim.set_lighting {shafts?, moonlight?}` for tests ([control protocol](control-protocol.md)).

## 8. Data flow

```text
SessionEnvironment (date, time, weather, WeatherSky)         [environment.rs; writer: EnvironmentChange]
   |-- derive(): sun_alt/az (sun_position) + moon_state(date,time) + light_attenuation(WeatherSky)
   v
update_sky (every frame; colours every 0.5 s or on revision)  [in_game/sky.rs]
   |-- SunLight: colour lightcolor_A, E = SUN * att.direct
   |-- ambient, clear colour, sky texture blend (unchanged)
   |-- SunDisc, MoonDisc (MoonMaterial uniforms: phase, limb, brightness)
   |-- MoonLight: direction, E(f(alpha), h(el), w(sun), att.moon)          [new in_game/moon.rs]
   v
shadow_carrier_system -> exactly one of {Sun, Moon}: shadow_maps_enabled + VolumetricLight
   v
light_shafts_system  -> VolumetricFog on cameras (quality), FogVolume follows camera (density from att.shafts / haze)
camera_light_layers_system -> camera RenderLayers {0} or {0,1}  (interior view / distance to player vehicle)
scenery clock (NightlightA) -> map-light pool (exclude lamps over the vehicle; interior-view scale), NoMapLighting swap (v2)
```

## 9. Performance budget (measured 2026-10-17)

**Rule:** at least 60 fps at all times (frame time ≤ 16.7 ms; 13.3 ms is the stricter target of the 74.9 Hz second display) on the user's machine: **RTX 3060 12 GB, 1920 × 1080, 16 cores**, in the Berlin-Spandau night scene with all of System 6 at its default quality. Full method, tables, screenshots and caveats: [lighting cones and benchmarks](lighting-cones.md). The numbers are GPU frame-time **deltas** in a synthetic street scene made GPU-bound with a 5.1 ms ALU ballast (noise ±0.15 ms); the absolute frame times of that scene are meaningless.

**The real game today** (windowed, vsync as the game default, Rathaus 2402/11279, 22:00 and noon, two viewpoints each): 258-269 fps, 3.7-3.9 ms per frame, p99 5.6-5.7 ms; GPU 1.3-2.0 ms, so the game is **CPU-bound**. Night costs the same as noon in these views. **Existing problem outside lighting:** the 1 % lows are 34-47 fps because of tile-streaming hitches of 25-140 ms; no lighting setting can fix that, but it breaks the "never below 60 fps" rule independently of this work (follow-up).

| Item | Setting | GPU ms (delta) | Notes |
| :--- | :--- | ---: | :--- |
| Sun god rays (Bevy volumetric fog) | 8 / 16 / 32 / 64 steps, day | +0.45 / **+0.95** / +1.95 / +3.9 | 0.06 ms per step; flat across volume size 100-1000 m, density, view direction, sun elevation 3-30°, jitter, HDR, MSAA |
| Sun god rays at night with the game's 54 lights | 16 / 32 steps | +2.7 / +4.9 | Bevy's shader runs the clustered-light loop at every step (about 2.4× the day cost); halving the lamps changed nothing |
| Sun shadow map | 4096² vs 2048² | +1.2 to +1.5 | keep 2048² |
| Cascades | 1 vs 4 | ±0.6 on the fog cost | |
| Cone: additive mesh | 16 / 48 / 100 / 200 | +0.1 / +0.5 / +1.0 / +1.4 | no depth fade without a prepass |
| Cone: ray-marched proxy, 8 steps | 16 / 48 / 100 / 200 | +0.15 / +0.5 / +1.1 / +2.1 | 4 steps at N = 200: +1.45; 16 steps: +3.2; camera inside a cone +0.4 |
| Depth prepass (for cone depth fade/clip) | N = 100 / 200 | +1.6 / +2.2 | unmeasured in the real game; the prepass also cut the synthetic night scene from 8.77 to 7.57 ms |
| Bevy volumetric **spot** lights | 1 / 4 spots, 32 steps | +4.5 / +7.1 | supported in Bevy 0.20 (`light.rs:1321-1332`, `volumetric_fog.wesl:340-445`) but rejected on cost |
| Real `SpotLight` shadow maps | 1 / 6 / 8 | +0.4 / +1.3 / +1.9 | 0.15-0.25 each; the game's headlight pool is shadowless |
| HDR (`Rgba16Float`) | MSAA off / 4×, with and without fog | −0.1 to +0.1 (noise) | colour target 50 → 100 MB at 1080p with 4× MSAA (1440p 89 → 177, 4K 199 → 398) |
| Bloom (`NATURAL`) | – | +0.3 | optional |
| MSAA 4× | – | +0.27 | |
| Mirror camera (render-to-texture) | 1 / 2 mirrors | +0.6 / +1.4-1.5 | about 0.7 ms per view, independent of target size (256×128 = 512×256); 2 mirrors at 512×256 every 2nd frame +0.9 |
| IBL per camera (`GeneratedEnvironmentMapLight`) | main camera | +1.2 | about 1 ms each: share one cube map |

**Decisions drawn from the numbers**

* **HDR on the main camera, always** (cost within noise; geometry pixels identical to LDR, mean difference 0.02/255; only the tonemapped clear colour in the sky region differs: mean 4.7-6.1). A camera with `Hdr` renders its main texture as `Rgba16Float` and the output pass writes the 8-bit target (`bevy_render-0.20.0/src/camera.rs:619-626`), so **mirror cameras get HDR for free with an 8-bit image target**. Bloom is optional (+0.3 ms).
* **Sun rays: default 16 steps** (+1.0 ms by day, about +2.5 ms at night), never Bevy's default of 64; camera-following 200 m `FogVolume`, `ambient_intensity` 0, shadow map 2048². Shafts end at the sun's cascade maximum distance (150 m).
* **Cones: the ray-marched proxy cone** (per-cone angle, range and colour via the model matrix and a per-instance tag), **hard cap 96 simultaneous cones, default 64 (about +0.75 ms)**, nearest by screen coverage with hysteresis; the additive mesh cone is the cheaper fallback. **No Bevy volumetric spots.** Pitfall: `AlphaMode::Add` shares the premultiplied pipeline, so the cone shader must return alpha 0.
* **Mirrors:** at most 2, every 2nd frame, 256×128, switched with `Camera::is_active` (not the `Camera3d` add/remove trick of the research prototype).
* **Volumetric lights on screen:** one directional carrier (sun by day, moon at night, never both) plus no volumetric spots.

**Night budget at 1080p on the 3060:** existing game GPU 2.0 + rays 2.5 + cones 0.75 + HDR 0.1 + bloom 0.3 + mirrors 0.9 = about **6.6 ms**, against 16.7 ms (13.3 ms on the DP-2 display). Ceiling for the lighting additions alone: **4.5 ms**. Limits: the scene is synthetic; the depth-prepass and overdraw costs and the CPU cost of many cone entities, mirrors and light assignment must be re-measured in the real game; cone quality is not tuned.

**Unified fallback ladder** (setting `graphics.light_shafts` for the rays, `graphics.light_cones` for the cones; both can be driven by one governor):

| Level | Name | What runs |
| ---: | :--- | :--- |
| 0 | **Full** | rays 16 steps (day: sun, night: moon if "night shafts" is on), cones 64 (cap 96), mirrors ≤ 2 every 2nd frame, bloom off (bloom is a Custom setting only; the ladder never turns it on) |
| 1 | **Fewer cones** | cones 48, then 24; far cones at 4 steps; mirrors every 4th frame (from this level on, OPTS-158) at 256×128 |
| 2 | **Headlights only** | lanterns' cones off, vehicle headlight cones only (cap 16) |
| 3 | **Cones off** | glows and point/spot lights only |
| 4 | **Sun rays only** | 8 steps, no bloom, one mirror picture every 4th frame |
| 5 | **All volumetrics off** | `VolumetricLight`, `VolumetricFog` and the `FogVolume` removed (zero GPU cost, `render.rs:247-262`); HDR stays |

**Quality mode (user decision, 2026-10-17: "give the user the choice and ability").** One setting `graphics.light_quality_mode` with two values:

* **Automatic** (default): a governor picks the ladder level from the measured frame time. It is frame-time based, because GPU timestamp queries exist only on Vulkan/DX12. It judges **missed deadlines**, not absolute frame time (an absolute 15 ms limit cannot work under a 60 Hz vsync, where every frame takes 16.7 ms and none can be shorter): a frame is *late* when it takes longer than 1.25 × the budget. One level down when at least 10 % of a full 120-frame window is late for 2 s (never more than one step per 5 s); one level up, as a probation, after 20 s without a single late frame in the window. The budget is the refresh interval of the window's monitor with vsync on, and `graphics.light_governor_target_fps` (default 60) with vsync off. The current level is shown in the Environment UI and the settings page.
* **Custom:** the governor never touches anything; every effect has its own control, on the settings page and the Environment UI: sun rays (off / low 8 / medium 16 / high 32 / ultra 64 steps), night (moon) shafts, cones for lanterns, cones for vehicle headlights, cone cap (0-96), cone depth fade, mirror count (0-2) and update rate, sky-cubemap reflections on glass, bloom (off / low / natural / high). The ladder levels are presets of these controls ("Apply level n to custom").

Switching from Automatic to Custom keeps the level reached so far as the starting values. Defaults at level 0: sun rays medium (16 steps), **night shafts on**, lantern and headlight cones on (64, cap 96), **cone depth fade on** (needs a depth prepass on the main camera; it is a custom-mode control and the first thing the ladder drops after "fewer cones"), mirrors 2 at 256×128 every 2nd frame, bloom off.

### 9.1 Implemented: settings, ladder state and governor (2026-10-17, `agent/lighting-settings`)

Rays, cones, light rooms, the sky cube map for glass and the mirror cameras are built (sections 6.6, 9.2, 9.3); bloom is built too (M-0122, 2026-11-16), but the ladder keeps it off in every row. **Bloom needs HDR:** `bloom.rs` removes the `Bloom` component from the main camera while it has no `Hdr`, so `graphics.bloom` has no effect with `graphics.hdr` off (the setting text says so). Intensities: Low 0.03 and High 0.10 are **unmeasured** (the +0.3 ms cost above was measured for Natural only). What exists is everything they **read** and the controls that drive it.

**State.** `opts_bevy::light_quality::LightQuality` is the resource the effects read: `mode` (`Automatic` or `Custom`), `level` (0-5), `shafts` (`Off`, `Low` 8, `Medium` 16, `High` 32, `Ultra` 64 steps), `night_shafts`, `lantern_cones`, `headlight_cones`, `cone_cap` (0-96), `cone_depth_fade`, `mirror_count` (0-2), `mirror_every` (1, 2 or 4), `glass_reflections`, `bloom`. Order of systems: input (settings) → governor → resolve, all in `LightQualitySet`; effects schedule `.after(LightQualitySet)`. HDR is not part of it.

**The ladder as implemented** (`ladder_preset(level)`; the table is a unit test):

| Level | Name | Rays | Night rays | Lantern cones | Headlight cones | Cone cap | Depth fade | Mirrors | Glass | Bloom |
| ---: | :--- | :--- | :--- | :--- | :--- | ---: | :--- | :--- | :--- | :--- |
| 0 | Full | medium (16) | on | on | on | 64 | on | 2, every 2nd frame | on | off |
| 1 | Fewer cones | medium | on | on | on | 48 | on | 2, every 2nd | on | off |
| 2 | Headlights only | medium | on | off | on | 16 | off | 2, every 2nd | on | off |
| 3 | Cones off | medium | on | off | off | 0 | off | 2, every 2nd | on | off |
| 4 | Sun rays only | low (8) | off | off | off | 0 | off | 1, every 4th frame | on | off |
| 5 | All volumetrics off | off | off | off | off | 0 | off | 1, every 4th frame | on | off |

Decisions: the "cones 48, then 24" of level 1 is **not** a sub-step; level 1 is 48 and the next rung goes straight to the 16 headlight cones (24 against 16 differs by about 0.1 ms in the table above). Depth fade (the prepass, +1.6-2.2 ms) goes at level 2, right after "fewer cones". Night rays go at level 4 (a moon ray costs about 2.4 times the day cost). Bloom is off by default and so in every row, which also satisfies "no bloom" at level 4. Glass reflections stay on (they cost nothing measurable). The "far cones at 4 steps" detail of level 1 belongs to the cone effect, which reads the level.

**Settings** (Graphics page, section *Lighting quality*, all live): `graphics.light_quality_mode` (`automatic` default, `custom`), `graphics.light_shafts`, `graphics.light_night_shafts`, `graphics.light_lantern_cones`, `graphics.light_headlight_cones`, `graphics.light_cone_cap`, `graphics.light_cone_depth_fade`, `graphics.mirror_count`, `graphics.mirror_rate` (1, 2, 4), `graphics.glass_reflections`, `graphics.bloom`, and `graphics.light_governor_target_fps` (30 to 240, default 60; the governor's deadline, see below; shown disabled in Custom) ([reference](../reference/settings.md)). In Automatic the ten controls are shown disabled with a note and display the values the governor applies now; the stored custom values stay untouched. In Custom the controls are authoritative and the governor does nothing. Switching **Automatic → Custom** writes the values of the level reached into the controls (so they are the starting values); **Custom → Automatic** restarts the governor at level 0.

**Governor** (`GovernorSettings`, a resource; the thresholds are named constants in `light_quality.rs` and the `Default` impl uses them). Rewritten on 2026-10-17 (`agent/governor-fix`): the first version judged the 95th-percentile frame time against 15 ms and 11 ms, which dropped to level 5 within 20 s under a 60 Hz vsync with huge GPU headroom (every frame takes 16.7 ms, p95 is 17-19 ms, and a frame can never be shorter than the refresh interval, so it could not recover either). It now judges **missed deadlines**:

* **Budget** `target_ms` (`GovernorBudget`, updated every frame by `update_governor_budget` from the primary window and its `Monitor`): with vsync on (present mode `Fifo`, `FifoRelaxed`, `AutoVsync`) it is `max(1000 / refresh rate of the window's monitor, 1000 / target fps)`, 16.67 ms when the refresh rate is unknown; with vsync off (`Immediate`, `Mailbox`, `AutoNoVsync`) it is `1000 / target fps`. The target fps is the setting `graphics.light_governor_target_fps` (30 to 240, default 60, live, only meaningful in Automatic and disabled in Custom). With vsync on it can only lengthen the budget: set 30 to accept 30 fps on a 144 Hz display. Note that with the default 60 and vsync on a 144 Hz display the budget is therefore 16.67 ms, not 6.9 ms; raise the setting to 144 to demand the full refresh rate.
* **Late frame:** longer than 1.25 × `target_ms` (a missed vblank shows as about 2 × the interval; ordinary jitter does not).
* **Down:** in a full window of 120 `Time<Real>` frames at least 10 % late for 2 s moves one level down; at least 5 s between two steps; level 0..=5; after a step the window starts again.
* **Up (probation):** after 20 s with zero late frames in a full window, one level up. If the level goes down again within 30 s of an up-step the wait before the next up-step doubles (20, 40, 80 s, capped at 160 s); after 5 minutes without a down-step it is 20 s again. Nothing is inferred from short frames, so this works under vsync.
* **Hitches:** a frame longer than 50 ms (tile streaming, 25-140 ms in the measurements) is not counted, neither in the window nor in the timers; a run of more than 3 such frames in a row is a real slowdown and counts.
* **Gate:** frames count only when `GovernorGate` is open (Automatic mode, app state `InGame`, the simulation not paused, the loading screen gone and loading complete, no map rebuild pending: `update_governor_gate`) and the window is focused and not minimised (`GovernorBudget::window_active`). Whenever the gate closes the window and timers are cleared (the level and the up-backoff stay), and the first 5 s after it opens again are ignored (shader and pipeline compilation, the first depth-prepass toggle).

Every change is logged once at INFO (`lighting quality level changed`, with `from`, `to`, `target_ms`, `late_share`, `vsync`, `name`). `sim.get` reports `light_quality {mode, level, level_name, values, target_ms, late_share, up_wait_s, vsync}`: `target_ms` is the budget in force, `late_share` the share of late frames in the window at the latest judgement (0..1), `up_wait_s` the current probation wait. The pure function is `step(state, settings, target_ms, frame_ms, dt)`, covered by unit tests (vsync 60 Hz never steps down; 25 % late frames walk down to level 5 and stay; recovery after 20 s; backoff doubling and reset; 144 Hz at a 100 fps target; 30 fps; hitch exclusion; warm-up).

**Environment page:** one row *Lighting quality* with a button *Automatic (level n: name)* / *Custom* that toggles the mode.

### 9.2 Implemented: cones and light rooms (2026-10-17, `agent/lighting-cones-rooms`)

**Cones** (`opts_bevy::light_cones`, details and deviations in [lighting cones, implementation](lighting-cones.md#implementation)): a ray-marched proxy cone per lit scenery lantern (`[light_enh_2]` with the `cone` flag) and per vehicle headlight (`[spotlight]` of the player vehicle, `[light_enh_2]` headlights of the others), at most `LightQuality::cone_cap` visible at a time (nearest by screen coverage, hysteresis 1.3, reselected every 0.15 s or at once on a settings change), switched by `lantern_cones` / `headlight_cones`, depth-faded through a `DepthPrepass` on the main camera while `cone_depth_fade` is on and a cone shines. The ladder levels act exactly as the table above says (tested for levels 0-5 and for a live change). The measured cost of the budget logic is in the cones note; the GPU side is the prototype's (64 cones about 0.75 ms, 96 about 1.1 ms; 1.3-1.5 ms with the depth clip) and **has not been re-measured in the game**.

**Rooms** (`opts_bevy::light_rooms`, section 4.8): cabin lights on layer 1, the main camera's layers `{0}` / `{0, 1}` by view and distance (12 / 15 m), the map light pool skips lamps over the vehicle and is dimmed by 0.5 in an interior view, `NoMapLighting` marker.

### 9.3 Implemented: sky cube map for glass and mirror cameras (2026-10-17, `agent/lighting-reflections`)

Steps 5 and 6 of the plan; design from the [reflections research](reflections-research.md), deviations below.

**Sky cube (`opts_bevy::sky_cube`, fed by `opts_game::in_game::sky_cube`).** While `LightQuality::glass_reflections` is on, the `MainCamera` carries one `GeneratedEnvironmentMapLight` that points at **one shared cube image** (`CUBE_SIZE` 64, `Rgba16Float`, kept in `SkyCubeState`; mirror cameras do not get it). The game side (`feed_sky_cube`, after `update_sky`) writes `SkyCubeInput` without touching `sky.rs`: zenith and horizon colours are the first and last row of the sky dome texture (so the weather's fog veil is already in it), the sun direction and elevation come from the `SessionEnvironment`, the sun colour from the sun light, the attenuations from `light_attenuation()` and the fog share from the visibility. The cube is a horizon-to-zenith gradient (exponent 0.5), a dark ground (`GROUND_SHARE` 0.3 of the horizon colour) and a sun spot (`SUN_SPOT_RADIANCE` 20 x direct attenuation, `cos^400`, only with the sun above the horizon). **Regeneration** (`should_regenerate`, pure and tested): the first cube at once, afterwards only when the environment revision changed, the sun elevation moved by more than `REGEN_SUN_DELTA_DEG` 2, or direct / ambient attenuation or the fog share moved by more than `WEATHER_EPS` 0.02, and never more often than every `REGEN_MIN_INTERVAL_S` 2 real seconds. The regeneration rewrites the image data in place (a few ms of CPU on a 64 x 64 x 6 cube, no new GPU object). **Intensity** `BASE_INTENSITY` 800 cd/m2 x `exposure(sun elevation, ambient attenuation)`: a smoothstep from -4 to +10 degrees with a floor of `NIGHT_EXPOSURE` 0.03, times the weather's ambient attenuation, updated every frame without regenerating, so night does not glow. With the setting off the components and the image are removed (the output is today's). Cost: Bevy filters the cube **every frame** (read from `generate.rs`: the bind groups and both compute passes are recorded per frame whatever changed, which answers research question Q-RF04), the measured +1.2 ms of the budget table is therefore paid constantly while the setting is on; the source regeneration itself is negligible. **Not measured with the real game**; the intensity is a compromise because the cube's diffuse part also lights every standard material (a little more light in shadow than before): tune `BASE_INTENSITY` against the screenshots.

**Glass look (`opts_bevy::glass`).** The model loader calls `glass::note_surface` for every material it builds (and for the glass pass of a transmap split) and the registry remembers `AlphaMode::Blend` materials with a glass-like texture name (`glas`, `glass`, `scheibe`, `fenster`, `window`, `verglas`, `windscreen`, `windshield`; vehicles and buildings alike). `sync_glass` applies, while `glass_reflections` is on: `perceptual_roughness` at most 0.06, `reflectance` at least 0.6, **`AlphaMode::Premultiplied`** (the lit specular is added at full strength instead of being faded with the texture alpha, so a nearly transparent window still mirrors the sky). **Milky glass (2026-10-18, Hamburg e-bus):** Bevy's premultiplied mode does nothing to the colour in the shader (`premultiply_alpha` returns it unchanged, read from `bevy_pbr 0.20`), so the lit *diffuse* colour of the window texture was added at full weight over the view through the glass whatever the alpha: the pale texture of a nearly transparent window turned the interior and the street white. The look now also swaps the colour texture for a **premultiplied copy** (colour x alpha in linear light, `glass::premultiply_rgba8`, fresh mip chain; one copy per source image, held weakly by the system and strongly by the materials showing it) and multiplies the base colour by its own alpha, so the diffuse part fades exactly as `Blend` fades it while the specular reflection keeps full strength. `GLASS_TINT` is now 1.0; glass whose texture cannot be decoded on the CPU keeps the original texture with the diffuse scaled by `GLASS_FALLBACK_TINT` 0.15. Turning the look off puts the original texture back. Test: `a_pale_window_texture_is_faded_by_its_alpha_while_the_look_is_on`. With the setting off the original values are restored exactly (tested). At most 256 materials change per frame. `[matl_envmap]` handling is not touched. The visual result of `premul` was **not inspected on screenshots** (research Q-RF03 stays open): `GLASS_TINT` and the roughness are the tuning knobs; the loader hook is one call, `ContentLoader::o3d_parts` is otherwise unchanged.

**Mirror cameras (`opts_bevy::mirrors`).** Details and the maths are in the module documentation; the decisions:

* **Identification deviates from the research**: a mirror pane is the part with the texture **`reflexion<N>.bmp`** (N 0 to 5), OMSI's own convention (about 800 mesh files in 92 vehicle folders, including the reference MAN SD77: panes `reflexion0` to `reflexion2`). The mirror *named* textures of the research (`sl_mirrors*.dds`, `nlc_side_mirror.dds`, `aussenspiegel.bmp`) are the housing of the same unit (measured on the MAN New Lions City: only 12 to 70 triangles of a mirror file use the pane texture, the rest the housing atlas), so replacing them would paint over the housing. Vehicles whose pane has another name (for example the C2 `t_c2_spiegel_*.tga`) keep their static texture. Panes sharing one material form a group with one camera (the two slots of a side mirror, the alternative mirror variants of a model; hidden members do not count).
* **Pose**: not the full planar reflection of the main camera (no oblique frustum in Bevy) but the research prototype's: the camera sits 5 cm in front of the pane and looks along the viewer ray reflected at the pane normal (`mirror_camera_pose`, proven in a unit test: the ray runs from the viewer's mirror image through the pane centre), vertical field of view = the angle the pane subtends from the viewer (20 to 70 degrees), projection aspect = the pane's own aspect.
* **UV**: the pane covers only a part of the texture; the dynamic material (a private copy per group, the pooled material is shared with AI buses) stretches the pane's UV rectangle over the whole picture (`pane_uv_transform`). The inspected panes have UVs that already run right to left as the driver sees them, so no mirroring is added (`MirrorSettings::flip_u`, developer override `OPTS_MIRROR_FLIP=u|v|uv`, `OPTS_MIRROR_SIZE=WxH`). **The picture's orientation was not verified on screen.**
* **Budget**: up to `MAX_CAMERAS` 6 groups get a camera (inactive ones cost nothing); `mirror_count` (0 to 2) groups are selected nearest to the viewer first, the others show their static texture; a selected group renders when it is in front of the main camera (`MIRROR_VIEW_COS` 0.2) and on its turn: `(frame + rank) % mirror_every == 0` (staggered, so two mirrors never render in the same frame at `mirror_every` 2), by toggling `Camera::is_active`. `mirror_count` 0 despawns the cameras and restores the static textures. Texture 256 x 128 `Bgra8UnormSrgb`, `Msaa::Off`, `order` -10, only the `PlayerVehicle`.
* **Parity**: the mirror camera has `Hdr` while the main camera has (copied each frame), the main camera's `DistanceFog`, but **`Tonemapping::None` and no colour grading** (deviation from "same tonemapping"): the picture is scene-linear radiance in the 8-bit target and is tonemapped once, by the main camera, when shown on the unlit pane; the look's tonemapper on both cameras would tonemap it twice. Highlights above 1.0 clip in the 8-bit target. The sky dome follows the `MainCamera` (acceptable: the offset to a mirror is a few metres against a 900 m dome); the clear colour is the main camera's (written for an HDR main camera: only visible where the dome is not).
* **Probe** (`cargo run -p opts-bevy --example reflections_probe`, offscreen 480 x 270, RTX 3060, no GPU validation errors): with `glass_reflections` on a face-on blended window brightens from rgb 124/150/186 to 144/169/199 (the sky veil), the ground and sky regions change by at most 5/255 (the cube's diffuse part is small in sun), and a mirror camera fills the pane with the scene behind the viewer (a red and a blue cube); a pane with plain UVs needs `OPTS_MIRROR_FLIP=u` to show the blue cube (right of the viewer) on the right, which confirms that the picture itself is the un-mirrored camera view and the mirroring is a property of the pane's UVs.
* **Not done / open**: the mirror view still renders its own shadow cascades (about 0.7 ms per view, measured in the cones note); shadows or detail are not reduced for the mirror view; the cost in the real game is not measured; `sim.get` reports `reflections.{sky_cube,glass,mirrors}`.

## 10. Files that change

| File | Change |
| :--- | :--- |
| `crates/opts-bevy/src/moon.rs` (new) | pure moon model, `MoonState`, tests (the table in 5.2) |
| `crates/opts-bevy/src/environment.rs` | `derive()` also stores the moon state; `LightAttenuation` / `light_attenuation()` replace the 0.55 constant; `attenuation()` becomes a wrapper |
| `crates/opts-game/src/in_game/sky.rs` | sun update uses `att.direct`; sun hidden below −2°; moon disc uses `MoonMaterial` and the model position; new sun/moon shadow-carrier system |
| `crates/opts-game/src/in_game/moon.rs` (new) | `MoonLight`, `MoonMaterial` (+ WESL shader), illuminance model, constants |
| `crates/opts-game/src/in_game/world.rs` | fallback light reads the same sun/moon/attenuation (drop the hour table) |
| `crates/opts-game/src/in_game/light_shafts.rs` (new) | `LightShaftPlugin`: camera `VolumetricFog`, `FogVolume` follower, quality ladder, governor |
| `crates/opts-game/src/look.rs` | none required; `Hdr` decision recorded here (6.3 item 4) |
| `crates/opts-game/src/in_game/camera.rs` | `camera_light_layers_system` (layers `{0}` / `{0,1}`) |
| `crates/opts-bevy/src/vehicle.rs` | interior `PointLight`s get `RenderLayers::layer(1)`; spotlights keep layer 0 |
| `crates/opts-bevy/src/scenery_runtime/{spawn,maplights,effects}.rs` | `NoMapLighting` marker; lamp-over-vehicle exclusion and interior-view scale in `choose_nearest`; v2 night material swap |
| `crates/opts-game/src/settings.rs`, `settings_registry/builtin.rs` and the `.ftl` files | `light_shafts`, `light_shafts_auto`, `moonlight`, `night_shafts` |
| `crates/opts-game/src/pause/environment.rs` | the three rows (section 7) |
| `crates/opts-game/src/control_environment.rs`, `docs/src/architecture/control-protocol.md` | `sim.get` moon fields, `sim.set_lighting` |
| `crates/opts-bevy/src/{sky_cube,glass,mirrors}.rs` (new), `reflections.rs` | sky cube map, glass look, mirror cameras (section 9.3); mirror cameras keep layers `{0}` and no `VolumetricFog` |
| `crates/opts-game/src/in_game/sky_cube.rs` (new) | feeds `SkyCubeInput` from the dome texture, the sun and the weather |

## 11. Open questions

| ID | Question | Impact |
| :--- | :--- | :--- |
| Q-LS01 | Do OMSI map lights light vehicles and the player's saloon at all? Not decidable from content; needs an OMSI experiment. | 🟡 decides whether 4.5 rules are fidelity or taste |
| Q-LS02 | Is `[nomaplighting]` exactly "not lit by map lights" (read here), or also "does not receive the tile light map"? 14 of 688 files combine it with `[LightMapMapping]`. | 🟢 |
| Q-LS03 | Does a lamp's own housing blow out under its pooled point light in OPTS (4.6)? Needs a night screenshot at a lamp. | 🟡 triggers the v2 swap |
| Q-LS04 | `MOON_PEAK` 900 lx and `MOON_PHASE_GAMMA` 0.5 against the game's exposure; the night ambient is nearly black (`envir.cfg`). | 🟡 look |
| Q-LS05 | Does `mond.bmp` (no alpha, light background) draw as a square today? | 🟢 solved by the `MoonMaterial` mask either way |
| Q-LS06 | Is the session clock UT or local solar time for the moon? Treated as UT (up to 0.5° of lunar motion per hour of offset). | 🟢 |
| Q-LS07 | `Hdr` for the shafts: cost and whether the look can stay identical. | 🟡 benchmark |
| Q-LS08 | Do alpha-blended window panes cast (partial) shadows, and so shafts in the cab? | 🟢 |
| Q-LS09 | Volumetric `SpotLight` / `PointLight` (code present in Bevy 0.20, docs say directional only): works, and what does a shadowed headlight cone cost? | 🟡 headlight cones |
| Q-LS10 | Shafts reach: raising the sun's `maximum_distance` for shafts versus a second coarse cascade set. | 🟡 |
| Q-LS11 | Formations (trains): cabin lights of all player units (24 each) or only the controlled unit. | 🟢 |
| Q-LS12 | `HAZE_BASE` (0.002 per metre) and how it combines with the weather agent's fog density. | 🟡 weather agent |
| Q-LS13 | Per-passenger "four lights" rule versus 639 cfgs with more than four `[interiorlight]` (per cfg, not per LOD?). | 🟢 |
| Q-LS14 | Night-shafts default (moon); a game-design choice. | 🟢 |

## 12. Test plan

| Level | Test |
| :--- | :--- |
| Unit, `opts_bevy::moon` | the 11-phase table (tolerance 10 min), `k` at new/full/quarter, waxing/waning flag, new moon near the sun, full opposite, a 29.53-day periodicity of `k` within 0.01, azimuth in 0..360, determinism; sample 2026-10-17 22:00 values |
| Unit, `light_attenuation` | clear gives 1, full overcast gives the current 0.55 direct and 0.8 ambient floor, monotone in cloud cover, `shafts` is 0 under solid cover |
| Unit, moonlight | illuminance 0 below the horizon and by day, monotone in phase and elevation, 0 at new moon |
| Unit, shadow carrier | sun carries at noon, moon at 23:00 near full moon, nothing at new moon midnight, hand-over with hysteresis (no flicker over 100 steps through −16°), exactly one `shadow_maps_enabled` directional light at every time of a simulated day |
| Unit, layers | `camera_light_layers_system`: exterior chase `{0}`, cockpit `{0,1}`, 12 m / 15 m hysteresis; interior `PointLight`s have layer 1 and spotlights layer 0; AI vehicle spawn has no `PointLight` |
| Unit, `NoMapLighting` | marker count equals the `.sco` flag; night swap restores the original handle by day; shared copy per material |
| Unit, `choose_nearest` | lamp inside the vehicle's footprint prism is skipped in interior view and not in exterior view |
| Unit, ladder | each setting level produces the expected components (`VolumetricFog` step count, `VolumetricLight` presence, `FogVolume` count); Off leaves none; governor steps down at 17.5 ms and up at 13 ms with the stated delays and never above the choice |
| Headless app | `MinimalPlugins` plus `EnvironmentPlugin`: advance the clock through dusk; the sun hides, the moon appears, the carrier swaps once |
| Control protocol | `sim.set_time` to a new moon night and a full moon night; `sim.get` moon fields; `sim.set_lighting` |
| Render (graphics agent) | screenshots: dusk with shafts through trees, full moon night, first quarter, new moon, cockpit with shafts, lamp housing close-up, bus interior at night from inside and outside, mirror view; the quality ladder at each level; compare the moon disc shape to the phase |
| Benchmark | section 6.5 matrix, filling section 9 |

## Provenance

* Content scans (2026-10-17): all `model*.cfg` under `Vehicles/` (3,568), all `.sco` under `Sceneryobjects/` (55,721), the `[object]` records of the 329 Berlin-Spandau tiles, `envir.cfg` and `Texture/mond.bmp` / `sonne.bmp` (header and pixels). Python 3 scripts, not kept.
* Bevy 0.20.0 source from the local cargo registry (`bevy_light`, `bevy_pbr`, `bevy_camera`, `bevy_render`, `bevy_app`); every claim carries its file and line.
* Moon model: low-precision lunar and solar series after Meeus, *Astronomical Algorithms*, ch. 25 and 47 (the formulas, not the code); phase function after Allen's lunar magnitude formula; reference phase times from published tables of lunar phases (principal phases, 2000-2025).
* **ADR-0002 attestation:** no OMSI executable or DLL was inspected. Only OMSI text and configuration files and one texture were read. No OMSI asset is in the repository.

## Interior views and light maps (2026-10-22)

* **Interior ambient.** In an interior view (cockpit, passenger) the main camera gets its own `AmbientLight` and the sky cube is scaled by `INTERIOR_AMBIENT_SCALE` (0.45): a cabin is lit through its windows and by its own lamps, not by the whole sky, and at full sky ambient the NF6D's dashboard and saloon looked flat and washed out (`light_rooms::interior_ambient_system`, `sky_cube`).
* **Light-map luminance.** The cameras run at a fixed physical exposure at which 1 cd/m² is black, so a `[matl_lightmap]` at factor 1 was invisible (the NF6D's `Scheinwerfer_A` lens and its tail and indicator lenses did not glow although the variable was 1). A light map now emits `factor × LIGHT_MAP_NITS` (100) (`vehicle_lights.rs`).
* **Light maps light the texture (2026-10-25).** A light map is a mask of the light's colour; the emitted picture is now the material's texture × light map (`opts_bevy::model::compose_light`, cached per pair) at gain 1 (`LIGHT_MAP_GAIN`; emission is drawn without exposure, `emissive_exposure_weight` 0, so 100 overdrove every lit texture to white: the MB C2's instrument display was a white panel). Checked: the C2's display shows its page, the MAN SD77's panel at night shows lit dials; the SD77's headlight lenses have no light map (dark before and after). ❓ Not checked: lamp lenses that glowed only through the old gain of 100 (the NF6D's `Scheinwerfer_A`; its headlights could not be switched on from the control protocol).

## Material overlays and light maps (M-0120, 2026-11-16)

* **Vehicle light maps follow their script variable every frame** (`vehicle_light_map_system`): the emission is the variable clamped to `0..=MAX_BRIGHTNESS` times `LIGHT_MAP_GAIN`. Only `NightlightA` is read from the clock. Interior light maps therefore follow the interior-light variables, not the clock.
* **`[nightmapmode]` 0-4 is not applied yet** (open, ❓). The mode is parsed (`SceneryObject::night_map_mode`) and never read; all variable-less light maps use `NightlightA`. The corpus census is in [M-0120](../roadmap/phase-12/M-0120.md#audit-table-2026-11-16).
* **Weather overlays are built and follow their variable** (vehicles): alpha = texture alpha × clamped variable, the part is hidden at 0. Scenery objects still hide them (10 uses in the corpus).

## 13. Spatial zones and the consumer contract (M-0115)

Status (2026-11-16): the zone model and the hysteresis tracker exist in `opts_bevy::spatial_zones`
(`model.rs`, `tracker.rs`); the detector that feeds them, the zone build at tile load and the debug
overlay do not. This section is the contract that consumers (reverb, light-room ambience, weather
shelter) code against. It is written before the detector so that the consumers do not depend on
its internals.

* **Zones.** A `SpatialZone` component (`id: ZoneId`, `kind: ZoneKind`, ground-plane box
  `min`/`max`) lives in the shared world. Only `ZoneKind::Tunnel` exists; the box is the stretch of
  road under cover. Zones are built at tile load and dropped at tile unload.
* **Transitions.** `ZoneEntered { zone, kind }` and `ZoneLeft { zone, kind }` are Bevy messages,
  one per crossing, per subject (the player vehicle or the camera). A consumer reads them with a
  `MessageReader`; it must not infer membership from the box alone, because the box does not know
  about hysteresis.
* **Membership rule.** A subject enters after 15 m of road under cover and leaves after the leave
  distance of the tracker (provisional: 5 m uncovered). Shorter covered runs (bridge canopies) and
  shorter gaps inside a tunnel do not produce transitions.
* **Rate.** The detector samples at most 10 Hz ([`SampleGate::RATE_HZ`]); a consumer that needs
  per-frame state must hold the last transition, not poll the detector.
* **Event shape.** The message shape is local to `opts_bevy` until M-0118 publishes the event
  taxonomy; the adapter then maps these messages onto the consolidated event type.
* **Not part of the contract.** Reverb DSP and light changes are consumers and belong to their own
  milestones; the zone does not change sun or rain by itself.
