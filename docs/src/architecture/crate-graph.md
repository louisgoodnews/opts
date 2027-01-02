# 📦 Crate Architecture & Dependency Graph

This document defines the architectural layers, crate boundaries, and dependency relationships across the OPTS workspace per [ADR-0005](../adr/0005-crate-architecture.md).

---

## 🏛️ Architecture Layers

The OPTS workspace enforces a strict, unidirectional 4-tier layering model. No upward dependencies or dependency cycles are permitted.

```mermaid
graph TD
    classDef foundation fill:#2d3748,stroke:#4a5568,stroke-width:2px,color:#fff;
    classDef domain fill:#1a365d,stroke:#2b6cb0,stroke-width:2px,color:#fff;
    classDef bridge fill:#234e52,stroke:#319795,stroke-width:2px,color:#fff;
    classDef app fill:#44337a,stroke:#805ad5,stroke-width:2px,color:#fff;

    %% Layer 0: Foundations
    subgraph L0 ["Layer 0 — Foundations & Diagnostics"]
        opts_debounce["opts-debounce<br/>• Trailing debounce of file-change events<br/>• No dependencies · Zero Bevy"]:::foundation
        opts_map_advice["opts-map-advice<br/>• Map load profile and advice heuristics<br/>• No dependencies · Zero Bevy"]:::foundation
        opts_logging["opts-logging<br/>• Non-blocking tracing writers<br/>• Subsystem file routing<br/>• Panic hook & crash telemetry"]:::foundation
        opts_cli["opts-cli<br/>• Control-protocol types<br/>• Command-line client<br/>• Zero Bevy"]:::foundation
        opts_debugging["opts-debugging<br/>• Invariant macros (OPTS-152 story D)<br/>• Std-only, no OPTS dependencies"]:::foundation
        opts_hardware["opts-hardware<br/>• Privacy-respecting hardware probe<br/>• Default recommendations<br/>• No network, no identifiers"]:::foundation
        opts_shell_icons["opts-shell-icons<br/>• Material Icons codepoints of the shell<br/>• No dependencies · Zero Bevy"]:::foundation
        opts_collision["opts-collision<br/>• Oriented-box contact (separating axes)<br/>• Velocity response & spatial grid<br/>• Zero Bevy · Zero File I/O"]:::foundation
        opts_hud_keys["opts-hud-keys<br/>• HUD message key tables<br/>• No dependencies · Zero Bevy"]:::foundation
        opts_shell_keys["opts-shell-keys<br/>• Shell message key tables<br/>• Depends on opts-shell-keys-help · Zero Bevy"]:::foundation
        opts_shell_keys_help["opts-shell-keys-help<br/>• Help overlay message keys and the keys! macro<br/>• No dependencies · Zero Bevy"]:::foundation
        opts_minimap_zoom_canvas["opts-minimap-zoom-canvas<br/>• Mini map speed zoom filter<br/>• RGBA8 pixel canvas<br/>• No dependencies · Zero Bevy"]:::foundation
        opts_save_error["opts-save-error<br/>• Save container error type<br/>• No dependencies · Zero Bevy"]:::foundation
        opts_load_problem["opts-load-problem<br/>• Load problem type and severity table<br/>• No dependencies · Zero Bevy"]:::foundation
        opts_vehicle_gears["opts-vehicle-gears<br/>• AI engine RPM and gear model<br/>• No dependencies · Zero Bevy"]:::foundation
    end

    %% Layer 1: Domain Core & Parsers
    subgraph L1 ["Layer 1 — Shared Types, Native Model, Legacy Readers"]
        opts_types["opts-types<br/>• Shared geometry & tile-grid maths<br/>• No file formats<br/>• Zero Bevy"]:::domain
        opts_l10n["opts-l10n<br/>• Fluent-subset parser, language packs<br/>• Checks & JSON interchange<br/>• No OMSI content"]:::domain
        opts_omsi["opts-omsi (facade)<br/>• Re-exports the OMSI reader crates at the old paths<br/>• Leaf adapter · Zero Bevy · Zero File I/O"]:::domain
        opts_omsi_reader["opts-omsi-reader<br/>• OMSI file base: install-relative lookup and reading<br/>• Bytes out, one error type<br/>• No dependencies · No Bevy · No format knowledge"]:::domain
        opts_omsi_binary["opts-omsi-binary<br/>• OMSI binary mesh readers: .o3d and .x<br/>• Bounds-checked byte cursor (OPTS-109 stage 3)<br/>• Parsers over byte slices<br/>• No Bevy · Zero File I/O"]:::domain
        opts_omsi_vehicles["opts-omsi-vehicles<br/>• OMSI vehicle readers: .bus, model.cfg, paths.cfg, .hof<br/>• Setvar catalogue and light reader<br/>• No Bevy · Zero File I/O"]:::domain
        opts_script_canvas["opts-script-canvas<br/>• OMSI script texture canvas: ScriptTextureCanvas, neutral glyph input, CpuScriptTexture<br/>• Depends on image only · Takes bytes, reads no files · No Bevy"]:::domain
        opts_omsi_map["opts-omsi-map<br/>• OMSI map readers: global.cfg, tiles, terrain, water<br/>• Chronology overlay and map writers<br/>• No Bevy · Zero File I/O"]:::domain
        opts_omsi_scenery["opts-omsi-scenery<br/>• OMSI scenery readers: .sco, .sli, crossings<br/>• Train consist reader<br/>• No Bevy · Zero File I/O"]:::domain
        opts_omsi_text["opts-omsi-text (facade)<br/>• .cfg, .cti, .oft, .org, ticketpack, money, humans<br/>• Re-exports scan, timetable, weather and sound<br/>• No Bevy · Zero File I/O"]:::domain
        opts_omsi_ailist["opts-omsi-ailist<br/>• Legacy [ailist]/[aigroup] AI lists<br/>• AI group and entry types<br/>• No dependencies · Zero Bevy · Zero File I/O"]:::domain
opts_holidays["opts-holidays<br/>• Map holiday calendar<br/>• Public and school holidays<br/>• No dependencies · Zero Bevy · Zero File I/O"]:::domain
opts_passenger_spec["opts-passenger-spec<br/>• Passenger files as sim specs<br/>• Pure conversions to opts-sim<br/>• Zero Bevy · Zero File I/O"]:::domain
opts_pedestrian_rules["opts-pedestrian-rules<br/>• Footpath walker rules<br/>• Crossings, separation, level of detail<br/>• Zero Bevy · Zero File I/O"]:::domain
        opts_omsi_rdy["opts-omsi-rdy<br/>• `.rdy` terrain-mesh reader (OPTS-110)<br/>• `.o3d`-format container, delegates to opts-omsi-binary<br/>• Parsers over byte slices · Zero Bevy · Zero File I/O"]:::domain
        opts_omsi_rra["opts-omsi-rra<br/>• `.rra` reader: keyword text, BMP, OLE2 (listed)<br/>• `.rra` files (74)<br/>• Zero Bevy · Zero File I/O"]:::domain
        opts_omsi_ocu["opts-omsi-ocu<br/>• Keyword-block list reader (OPTS-112)<br/>• `.ocu` files (9)<br/>• Depends on opts-omsi-scan · Zero Bevy · Zero File I/O"]:::domain
        opts_omsi_amf["opts-omsi-amf<br/>• Add-on manifest reader (OPTS-113)<br/>• `.amf` files (43)<br/>• Depends on opts-omsi-scan · Zero Bevy · Zero File I/O"]:::domain
        opts_omsi_oop["opts-omsi-oop<br/>• Option-preset reader (OPTS-114)<br/>• `.oop` files (75)<br/>• Depends on opts-omsi-scan · Zero Bevy · Zero File I/O"]:::domain
        opts_omsi_olf["opts-omsi-olf<br/>• `.olf` language tables (reader, OPTS-115)<br/>• `.olf` files (42)<br/>• No dependencies · Zero Bevy · Zero File I/O"]:::domain
        opts_omsi_html["opts-omsi-html<br/>• `.html` structural reader (OPTS-116)<br/>• `.html` files (1,318)<br/>• No dependencies · Zero Bevy · Zero File I/O"]:::domain
        opts_omsi_kyb["opts-omsi-kyb<br/>• Key-name table reader (OPTS-117)<br/>• `.kyb` files (2)<br/>• Depends on opts-omsi-scan · Zero Bevy · Zero File I/O"]:::domain
        opts_omsi_off["opts-omsi-off<br/>• Keyword-block item-list reader (OPTS-118)<br/>• `.off` files (7 on 2026-11-29)<br/>• Depends on opts-omsi-scan · Zero Bevy · Zero File I/O"]:::domain
        opts_omsi_xsli["opts-omsi-xsli<br/>• XML reader (`.xsli`, 5 files)<br/>• No internal dependencies · Zero Bevy · Zero File I/O"]:::domain
        opts_omsi_itx["opts-omsi-itx<br/>• Line-based texture download list reader (OPTS-120)<br/>• `.itx` files (10)<br/>• No internal dependencies · Zero Bevy · Zero File I/O"]:::domain
        opts_omsi_ipr["opts-omsi-ipr<br/>• Line-based HTTP-date reader (OPTS-121)<br/>• `.ipr` files (10)<br/>• Depends on thiserror · Zero Bevy · Zero File I/O"]:::domain
        opts_omsi_kennz["opts-omsi-kennz<br/>• Line-record reader (`.kennz`, 2 files)<br/>• No internal dependencies · Zero Bevy · Zero File I/O"]:::domain
        opts_omsi_sichtbar["opts-omsi-sichtbar<br/>• Keyword-block spline reader (OPTS-123)<br/>• `.sichtbar` files (6)<br/>• Depends on opts-omsi-scan · Zero Bevy · Zero File I/O"]:::domain
        opts_omsi_dat["opts-omsi-dat<br/>• Star-table reader (`helper/stars.dat`)<br/>• `.dat` files (5; 1 OMSI-owned)<br/>• thiserror · Zero Bevy · Zero File I/O"]:::domain
        opts_omsi_scan["opts-omsi-scan<br/>• OMSI keyword-block scanner and text decoding<br/>• Positional value parsers<br/>• No Bevy · File reads only through `opts-omsi-reader`"]:::domain
        opts_omsi_timetable["opts-omsi-timetable<br/>• OMSI timetable readers: Busstops.cfg, .ttp, .ttl, .ttr<br/>• Timetable query model and interpolation<br/>• No Bevy · Zero File I/O (folder loader excepted)"]:::domain
        opts_omsi_weather["opts-omsi-weather<br/>• OMSI weather readers: .owt presets, clouds.cfg, .dsc names<br/>• Weather folder loader<br/>• No Bevy · Zero File I/O (folder loader excepted)"]:::domain
        opts_omsi_sound["opts-omsi-sound<br/>• OMSI sound.cfg reader: [sound] and [loopsound] definitions<br/>• Modifiers and volume curves<br/>• No Bevy · Zero File I/O"]:::domain
        opts_wav["opts-wav<br/>• RIFF/WAVE decoder (PCM 8/16/24, float 32)<br/>• Samples to interleaved f32<br/>• No dependencies · Zero Bevy"]:::domain
        opts_gltf_rules["opts-gltf-rules<br/>• OPTS glTF importer rules (OPTS-213)<br/>• Reads a glb JSON header · Zero Bevy"]:::foundation
        opts_vdf["opts-vdf<br/>• Valve KeyValues (VDF) parser<br/>• Steam library and app manifest text<br/>• No dependencies · Zero Bevy"]:::domain
        opts_steam["opts-steam<br/>• Steam library and OMSI install discovery<br/>• Reads libraryfolders.vdf and app manifests<br/>• No Bevy"]:::domain
        opts_position_tag["opts-position-tag<br/>• Player position text for log messages<br/>• Process-wide tile and world coordinates<br/>• No dependencies · Zero Bevy"]:::domain
        opts_model["opts-model<br/>• Native content model & TOML form<br/>• ContentSource trait<br/>• No OMSI knowledge"]:::domain
        opts_edit["opts-edit<br/>• Editor document layer (native tile, moves, undo)<br/>• Atomic save and native load in io · Zero Bevy"]:::domain
        opts_challenge_model["opts-challenge-model<br/>• Challenge rules, challenge, run events and result<br/>• No dependencies · Zero Bevy · Zero File I/O"]:::domain
        opts_importer["opts-importer<br/>• opts-omsi to opts-model<br/>• The only crate that knows both"]:::domain
        opts_core["opts-core (temporary facade)<br/>• Re-exports opts-omsi and opts-l10n at the old paths<br/>• Removed when the last consumer is migrated"]:::domain
    end

    %% Layer 2: Domain Simulation & Engine Bridges
    subgraph L2 ["Layer 2 — Simulation & Engine Presentation Bridges"]
        opts_sim["opts-sim<br/>• Vehicle physics & kinematics<br/>• Drivetrain, suspension, steering<br/>• Script VM bytecode interpreter<br/>• Zero Bevy · Zero File I/O"]:::bridge
        opts_sim_passengers["opts-sim-passengers<br/>• Passenger model: boarding, tickets, seats<br/>• Standing places and getting off<br/>• Zero Bevy · Zero File I/O"]:::bridge
        opts_sim_passenger_model["opts-sim-passenger-model<br/>• Passenger data: cabin, paths, tickets<br/>• Path graph of a cabin and the random source<br/>• No dependencies · Zero Bevy · Zero File I/O"]:::bridge
        opts_sim_pedestrian["opts-sim-pedestrian<br/>• Footpath lanes & lane network<br/>• Walkers and gait (OPTS-066, stage 2)<br/>• Zero Bevy · Zero File I/O"]:::domain
        opts_sim_powertrain["opts-sim-powertrain<br/>• Traction battery, inverter, electric motor<br/>• Brake blending as numbers (OPTS-363)<br/>• No internal dependencies · Zero Bevy · Zero File I/O"]:::bridge
        opts_sim_rail["opts-sim-rail<br/>• Trains on the track network<br/>• Bogie poses, longitudinal dynamics<br/>• Zero Bevy · Zero File I/O"]:::domain
        opts_sim_script["opts-sim-script<br/>• OMSI script compiler and stack machine<br/>• Split out of opts-sim (OPTS-066)<br/>• Zero Bevy · Zero File I/O"]:::domain
        opts_script_lang["opts-script-lang<br/>• Scripting language: lexer, parser, diagnostics<br/>• No internal dependencies · Zero Bevy · Zero File I/O"]:::bridge
        opts_vbl["opts-vbl<br/>• Pure-Rust VBL front-end compiling .vbl to opts-script-lang bytecode<br/>• Zero Bevy · Zero File I/O"]:::bridge
        opts_traffic["opts-traffic<br/>• Lane graph & car following<br/>• Conflict zones, right of way<br/>• Zero Bevy"]:::bridge
        opts_traffic_lanes["opts-traffic-lanes<br/>• Lane graph, geometry<br/>• Conflict zones, neighbour lanes, course resolve<br/>• Zero Bevy · Zero File I/O"]:::bridge
        opts_traffic_density["opts-traffic-density<br/>• Density curves and per-lane densities<br/>• Deterministic rng for the picks<br/>• No dependencies · Zero Bevy · Zero File I/O"]:::bridge
        opts_car_following["opts-car-following<br/>• Intelligent Driver Model<br/>• Vehicle classes & driver parameters<br/>• Zero Bevy · Zero File I/O"]:::bridge
        opts_signals["opts-signals<br/>• Traffic-light programs<br/>• Aspect shown to each vehicle<br/>• Zero Bevy · Zero File I/O"]:::bridge
        opts_scripted_drive["opts-scripted-drive<br/>• Pedals from the desired acceleration<br/>• Script torque back to acceleration<br/>• Zero Bevy · Zero File I/O"]:::bridge
        opts_scene_trace["opts-scene-trace<br/>• Scene trace records and store<br/>• Bevy types, no OMSI"]:::bridge
        opts_spatial_zones["opts-spatial-zones<br/>• Ceilings and tunnels<br/>• Sampling, tracking, overlays"]:::bridge
        opts_spatial_zones_core["opts-spatial-zones-core<br/>• Hysteresis tracker, 10 Hz sample gate, membership step<br/>• Re-exports the zone model at the old paths<br/>• Zero Bevy · Zero File I/O"]:::bridge
        opts_spatial_zones_model["opts-spatial-zones-model<br/>• Zone model, ceiling rule, tile bookkeeping<br/>• Overlay geometry, zones.query payload<br/>• No dependencies · Zero Bevy · Zero File I/O"]:::bridge
        opts_terrain_core["opts-terrain-core<br/>• Tile height grid, carve, alignment, aligned-spline strips<br/>• Ground query and spline pose<br/>• Zero Bevy · Zero File I/O"]:::bridge
        opts_stream_budget["opts-stream-budget<br/>• Tile-streaming frame budget<br/>• Wanted and evictable tiles<br/>• Zero Bevy · Zero File I/O"]:::bridge
        opts_traffic_weather["opts-traffic-weather<br/>• Grip and fog for AI drivers<br/>• Car-following parameter rules<br/>• Zero Bevy · Zero File I/O"]:::bridge
        opts_vehicle_traits["opts-vehicle-traits<br/>• Traffic traits of a vehicle type<br/>• Mapped onto the driver parameters<br/>• Zero Bevy · Zero File I/O"]:::bridge
        opts_kinematic["opts-kinematic<br/>• Cheap kinematic acceleration (M-0103)<br/>• Drive torque curve over speed<br/>• Zero Bevy · Zero File I/O"]:::bridge
        opts_challenge["opts-challenge (facade)<br/>• Re-exports the challenge model and the scorer at the old paths<br/>• Zero Bevy"]:::bridge
        opts_challenge_scorer["opts-challenge-scorer<br/>• Applies run events to a challenge<br/>• Produces the challenge result<br/>• Zero Bevy · Zero File I/O"]:::bridge
        opts_audio["opts-audio<br/>• Sound engine: clips, emitters, voice budget<br/>• Distance fade and mix buses<br/>• Bevy types, no file formats"]:::bridge
        opts_audio_curves["opts-audio-curves<br/>• Gain curves: distance fade, dB, percent, semitones<br/>• No dependencies · Zero Bevy · Zero File I/O"]:::bridge
        opts_light_quality["opts-light-quality<br/>• Effective lighting quality and fallback ladder<br/>• Automatic frame-time governor<br/>• Bevy types"]:::bridge
        opts_light_quality_core["opts-light-quality-core<br/>• Shafts, light mode and bloom levels<br/>• Names and parsers<br/>• Zero Bevy · Zero File I/O"]:::bridge
        opts_main_camera["opts-main-camera<br/>• MainCamera marker (the player's view)<br/>• Bevy types"]:::bridge
        opts_catalogue["opts-catalogue<br/>• Installation scan into a catalogue<br/>• Map & vehicle lists"]:::bridge
        opts_gui["opts-gui<br/>• Material Design 3 tokens<br/>• Reusable UI widgets<br/>• Glassmorphism layout<br/>• Bevy UI integration"]:::bridge
        opts_theme_files["opts-theme-files<br/>• RON theme files in the config folder<br/>• Discovery and contrast-checked loading<br/>• No Bevy"]:::bridge
        opts_bevy["opts-bevy<br/>• 3D mesh loaders & materials<br/>• Coordinate system mapping<br/>• ECS VehicleController bridge<br/>• Scenery object spawning"]:::bridge
        opts_bevy_core["opts-bevy-core<br/>• Lower Bevy facade (OPTS-127, option a)<br/>• Bevy re-export and the IsResource helper<br/>• The leaves import Bevy through it"]:::bridge
        opts_bevy_bus_stops["opts-bevy-bus-stops<br/>• Bus stop marker component of the map<br/>• Bevy-facing leaf"]:::bridge
        opts_bevy_ground["opts-bevy-ground<br/>• Ground texture CPU images and BC decoding<br/>• Tile ground composition<br/>• Bevy-facing leaf"]:::bridge
        opts_bevy_instancing["opts-bevy-instancing<br/>• Mesh instancing layers (dedupe, static merge)<br/>• render.stats diagnostics<br/>• Bevy-facing leaf"]:::bridge
        opts_bevy_moon_material["opts-bevy-moon-material<br/>• Moon disc material and its shader<br/>• Bevy-facing leaf"]:::bridge
        opts_bevy_season["opts-bevy-season<br/>• Season state and snow cover folders<br/>• No dependencies · Zero Bevy"]:::bridge
        opts_bevy_texture_sentinel["opts-bevy-texture-sentinel<br/>• Benchmark-only missing-texture sentinel<br/>• Bevy-facing leaf"]:::bridge
        opts_road_surf["opts-road-surf<br/>• Road-texture unevenness: .surf height maps and texture strips<br/>• Synthetic roughness per surface type<br/>• No Bevy"]:::bridge
        opts_world_stats["opts-world-stats<br/>• World counters, positions and camera setup<br/>• Bevy types, no I/O"]:::bridge
        opts_world_load["opts-world-load<br/>• The in-progress world load: WorldLoadJob and its closure (OPTS-064)<br/>• Bevy systems over the split crates; no opts-game dependency"]:::bridge
        opts_vehicle_script_texture["opts-vehicle-script-texture<br/>• Script texture canvases and colour maps<br/>• Bevy types, no I/O"]:::bridge
    end

    %% Layer 3: Application Executables & Tools
    subgraph L3 ["Layer 3 — Application Executables & Tooling"]
        opts_exhaust["opts-exhaust<br/>• Exhaust plumes of the vehicles nearest the camera<br/>• Puff emission, outlets, distance fade<br/>• Bevy systems over opts-bevy and opts-sim"]:::app
        opts_game_state["opts-game-state<br/>• App states, alerts and viewpoint keys<br/>• Facade over the split-out state crates (OPTS-084)<br/>• Bevy-facing type crate: no systems, no I/O"]:::app
        opts_in_game_types["opts-in-game-types<br/>• In-game components, resources and load stages<br/>• Bevy types over opts-bevy · No systems, no I/O"]:::app
        opts_ground_height["opts-ground-height<br/>• Ground index of the resident tiles<br/>• Road samples, terrain and surface plates by cell<br/>• Bevy types over opts-bevy · No systems, no I/O"]:::app
        opts_session_vehicles["opts-session-vehicles<br/>• Session registry types: ids, lifecycle, spawn requests<br/>• The vehicle record and its saved state<br/>• Bevy types over opts-bevy · No systems, no I/O"]:::app
        opts_game_settings["opts-game-settings<br/>• GameSettings with defaults, session overlay and baseline<br/>• The colour look types<br/>• Bevy types over opts-bevy and opts-gui · No file I/O"]:::app
        opts_rail_state["opts-rail-state<br/>• Vehicle part box, composed units and the player's rail vehicle<br/>• Bevy types over opts-bevy and opts-sim · No systems, no I/O"]:::app
        opts_fleet_number["opts-fleet-number<br/>• Vehicle fleet number from the .org registration list<br/>• Bevy systems over opts-bevy types"]:::app
        opts_mesh_dir["opts-mesh-dir<br/>• Base folder of a vehicle's mesh paths<br/>• Config folder or model folder, by resolved meshes"]:::app
        opts_consist_plan["opts-consist-plan<br/>• Where each file of a consist goes: coupling chain and formation cars<br/>• Pure geometry over manifests (no entities)"]:::app
        opts_tree_foliage["opts-tree-foliage<br/>• Foliage rule of scenery trees: leaf textures, mesh trees<br/>• Pure Rust (opts-model only)"]:::app
        opts_world_session["opts-world-session<br/>• Resolved content paths and the menu request for a world session"]:::app
        opts_shell_calendar["opts-shell-calendar<br/>• Date and time steppers and choice chips<br/>• Bevy UI over opts-bevy and opts-gui"]:::app
        opts_shell_dialog["opts-shell-dialog<br/>• Confirmation dialogs and their answer systems<br/>• Bevy UI over opts-gui"]:::app
        opts_shell_nav["opts-shell-nav<br/>• Screen registry, rail frame, back stack and Esc<br/>• Banners and the shell content area<br/>• Bevy UI over opts-bevy, opts-gui and opts-game-state"]:::app
        opts_notification["opts-notification<br/>• Toasts, and errors with their durable place<br/>• Refused-navigation toast system<br/>• Bevy UI over opts-gui, opts-shell-nav and opts-shell-keys"]:::app
        opts_settings_io["opts-settings-io<br/>• settings.toml and settings.db file I/O<br/>• Background settings writer (one thread, newest copy per file)<br/>• Free functions over opts-game-state types"]:::app
        opts_attachments["opts-attachments<br/>• Spline attachment placements along splines<br/>• Map-wide spline index<br/>• Zero file I/O · Bevy transforms over opts-bevy"]:::app
        opts_tile_loading["opts-tile-loading<br/>• Tile load-all and radius decisions (M-0080)<br/>• Streaming budget and residency as pure functions<br/>• Pure Rust over opts-hardware, opts-stream-budget and opts-game-state"]:::app
        opts_new_game_types["opts-new-game-types<br/>• Plan-a-drive catalogue and choice types<br/>• Trip choice and planner date arithmetic<br/>• Bevy derives over opts-bevy and opts-shell-calendar"]:::app
        opts_repaints["opts-repaints<br/>• Vehicle repaint discovery for the new-game vehicle tab<br/>• .bus, model.cfg and .cti chain as pure file reads<br/>• Over opts-bevy, opts-core, opts-new-game-types and opts-steam"]:::app
        opts_app_args["opts-app-args<br/>• AppArgs: the parsed command line as a Bevy resource<br/>• Bevy resource over opts-cli"]:::app
        opts_catalogue_service["opts-catalogue-service<br/>• Startup of the SQLite catalogue and menu lists<br/>• Background discovery thread and selection reconciliation<br/>• Bevy systems over opts-catalogue, opts-steam, opts-repaints and opts-game-state"]:::app
        opts_traffic_schedule["opts-traffic-schedule<br/>• Timetable logic for scheduled vehicles<br/>• Which runs are on the road at a clock time, and where a run is along its stops<br/>• Pure functions over opts-core"]:::app
        opts_pause_report["opts-pause-report<br/>• Report dialog state for the pause menu<br/>• Bevy state over opts-bevy"]:::app
        opts_hud_widgets["opts-hud-widgets<br/>• HUD widget slots, vehicle kinds and descriptors<br/>• Built-in widget registry<br/>• Bevy CameraMode via opts-bevy"]:::app
        opts_anti_alias["opts-anti-alias<br/>• Main camera anti-aliasing mode (off, MSAA 4x, SMAA)<br/>• Bevy render components only<br/>• Depends on opts-bevy for the main camera marker"]:::app
        opts_ambient_occlusion["opts-ambient-occlusion<br/>• Main camera ambient occlusion mode (off, on), granted only without MSAA<br/>• Bevy render components only<br/>• Depends on opts-bevy and opts-anti-alias"]:::app
        opts_game["opts-game (Binary)<br/>• Main simulation executable<br/>• AppState orchestrator<br/>• Main menu & UI flow"]:::app
        opts_benchmark["opts-benchmark (Binary)<br/>• Scenery load verification<br/>• Off-screen worker & supervisor"]:::app
        opts_tools["opts-tools (Binary: opts)<br/>• CLI asset inspector<br/>• Mesh & texture converter<br/>• Dependency & format validator"]:::app
        opts_debugger["opts-debugger (Binary)<br/>• Development toolkit (OPTS-096), skeleton<br/>• No game crate depends on it"]:::app
    end

    %% Dependencies
    opts_ambient_occlusion --> opts_anti_alias
    opts_ambient_occlusion --> opts_bevy
    opts_anti_alias --> opts_bevy
    opts_app_args --> opts_bevy
    opts_app_args --> opts_cli
    opts_attachments --> opts_bevy
    opts_attachments --> opts_core
    opts_attachments --> opts_importer
    opts_audio --> opts_audio_curves
    opts_audio --> opts_bevy_core
    opts_audio --> opts_main_camera
    opts_benchmark --> opts_bevy
    opts_benchmark --> opts_bevy_ground
    opts_benchmark --> opts_catalogue
    opts_benchmark --> opts_core
    opts_benchmark --> opts_game
    opts_benchmark --> opts_importer
    opts_benchmark --> opts_model
    opts_benchmark --> opts_sim
    opts_benchmark --> opts_traffic
    opts_bevy --> opts_audio
    opts_bevy --> opts_bevy_bus_stops
    opts_bevy --> opts_bevy_core
    opts_bevy --> opts_bevy_ground
    opts_bevy --> opts_bevy_instancing
    opts_bevy --> opts_bevy_moon_material
    opts_bevy --> opts_bevy_season
    opts_bevy --> opts_bevy_texture_sentinel
    opts_bevy --> opts_cli
    opts_bevy --> opts_core
    opts_bevy --> opts_debounce
    opts_bevy --> opts_debugging
    opts_bevy --> opts_importer
    opts_bevy --> opts_light_quality
    opts_bevy --> opts_light_quality_core
    opts_bevy -.->|diagnostics| opts_logging
    opts_bevy --> opts_main_camera
    opts_bevy --> opts_model
    opts_bevy --> opts_position_tag
    opts_bevy --> opts_scene_trace
    opts_bevy --> opts_sim
    opts_bevy --> opts_spatial_zones
    opts_bevy --> opts_terrain_core
    opts_bevy --> opts_traffic
    opts_bevy --> opts_traffic_schedule
    opts_bevy --> opts_types
    opts_bevy_bus_stops --> opts_bevy_core
    opts_bevy_ground --> opts_bevy_core
    opts_bevy_instancing --> opts_bevy_core
    opts_bevy_moon_material --> opts_bevy_core
    opts_bevy_texture_sentinel --> opts_bevy_core
    opts_catalogue --> opts_importer
    opts_catalogue --> opts_model
    opts_catalogue --> opts_types
    opts_catalogue --> opts_vbl
    opts_catalogue_service --> opts_app_args
    opts_catalogue_service --> opts_bevy
    opts_catalogue_service --> opts_catalogue
    opts_catalogue_service --> opts_game_state
    opts_catalogue_service --> opts_gui
    opts_catalogue_service --> opts_new_game_types
    opts_catalogue_service --> opts_repaints
    opts_catalogue_service --> opts_settings_io
    opts_catalogue_service --> opts_steam
    opts_challenge --> opts_challenge_model
    opts_challenge --> opts_challenge_scorer
    opts_challenge_scorer --> opts_challenge_model
    opts_cli --> opts_debugging
    opts_consist_plan --> opts_bevy
    opts_consist_plan --> opts_core
    opts_core --> opts_l10n
    opts_core --> opts_omsi
    opts_edit --> opts_model
    opts_exhaust --> opts_bevy
    opts_exhaust --> opts_sim
    opts_fleet_number --> opts_bevy
    opts_fleet_number --> opts_core
    opts_game --> opts_ambient_occlusion
    opts_game --> opts_anti_alias
    opts_game --> opts_app_args
    opts_game --> opts_attachments
    opts_game --> opts_bevy
    opts_game --> opts_catalogue
    opts_game --> opts_catalogue_service
    opts_game --> opts_cli
    opts_game --> opts_collision
    opts_game --> opts_core
    opts_game --> opts_debugging
    opts_game --> opts_exhaust
    opts_game --> opts_game_state
    opts_game --> opts_gui
    opts_game --> opts_hardware
    opts_game --> opts_hud_keys
    opts_game --> opts_hud_widgets
    opts_game --> opts_l10n
    opts_game --> opts_load_problem
    opts_game -.->|diagnostics| opts_logging
    opts_game --> opts_map_advice
    opts_game --> opts_minimap_zoom_canvas
    opts_game --> opts_model
    opts_game --> opts_new_game_types
    opts_game --> opts_notification
    opts_game --> opts_passenger_spec
    opts_game --> opts_pause_report
    opts_game --> opts_repaints
    opts_game --> opts_save_error
    opts_game --> opts_settings_io
    opts_game --> opts_shell_calendar
    opts_game --> opts_shell_dialog
    opts_game --> opts_shell_icons
    opts_game --> opts_shell_keys
    opts_game --> opts_shell_nav
    opts_game --> opts_sim
    opts_game --> opts_steam
    opts_game --> opts_stream_budget
    opts_game --> opts_theme_files
    opts_game --> opts_tile_loading
    opts_game --> opts_traffic
    opts_game --> opts_traffic_schedule
    opts_game --> opts_vehicle_gears
    opts_game --> opts_world_load
    opts_game_settings --> opts_bevy
    opts_game_settings --> opts_gui
    opts_game_state --> opts_game_settings
    opts_game_state --> opts_ground_height
    opts_game_state --> opts_hud_keys
    opts_game_state --> opts_in_game_types
    opts_game_state --> opts_rail_state
    opts_game_state --> opts_session_vehicles
    opts_ground_height --> opts_bevy
    opts_ground_height --> opts_collision
    opts_ground_height --> opts_core
    opts_ground_height --> opts_model
    opts_ground_height --> opts_road_surf
    opts_gui --> opts_l10n
    opts_hud_widgets --> opts_bevy
    opts_importer --> opts_model
    opts_importer --> opts_omsi
    opts_importer --> opts_omsi_reader
    opts_in_game_types --> opts_bevy
    opts_light_quality --> opts_bevy_core
    opts_light_quality --> opts_light_quality_core
    opts_main_camera --> opts_bevy_core
    opts_mesh_dir --> opts_bevy
    opts_mesh_dir --> opts_model
    opts_model --> opts_types
    opts_new_game_types --> opts_bevy
    opts_new_game_types --> opts_shell_calendar
    opts_notification --> opts_bevy
    opts_notification --> opts_gui
    opts_notification --> opts_shell_keys
    opts_notification --> opts_shell_nav
    opts_omsi --> opts_omsi_binary
    opts_omsi --> opts_omsi_map
    opts_omsi --> opts_omsi_scenery
    opts_omsi --> opts_omsi_text
    opts_omsi --> opts_omsi_vehicles
    opts_omsi --> opts_wav
    opts_omsi_amf --> opts_omsi_scan
    opts_omsi_binary --> opts_omsi_text
    opts_omsi_kyb --> opts_omsi_scan
    opts_omsi_map --> opts_omsi_ailist
    opts_omsi_map --> opts_omsi_text
    opts_omsi_map --> opts_types
    opts_omsi_ocu --> opts_omsi_scan
    opts_omsi_off --> opts_omsi_scan
    opts_omsi_oop --> opts_omsi_scan
    opts_omsi_rdy --> opts_omsi_binary
    opts_omsi_reader --> opts_types
    opts_omsi_rra --> opts_omsi_binary
    opts_omsi_rra --> opts_omsi_scan
    opts_omsi_scan --> opts_omsi_reader
    opts_omsi_scenery --> opts_omsi_binary
    opts_omsi_scenery --> opts_omsi_text
    opts_omsi_scenery --> opts_omsi_vehicles
    opts_omsi_scenery --> opts_types
    opts_omsi_sichtbar --> opts_omsi_scan
    opts_omsi_text --> opts_omsi_scan
    opts_omsi_text --> opts_omsi_sound
    opts_omsi_text --> opts_omsi_timetable
    opts_omsi_text --> opts_omsi_weather
    opts_omsi_timetable --> opts_omsi_scan
    opts_omsi_vehicles --> opts_omsi_text
    opts_omsi_vehicles --> opts_script_canvas
    opts_omsi_weather --> opts_omsi_scan
    opts_passenger_spec --> opts_core
    opts_passenger_spec --> opts_sim
    opts_pause_report --> opts_bevy
    opts_pedestrian_rules --> opts_signals
    opts_pedestrian_rules --> opts_sim_pedestrian
    opts_rail_state --> opts_bevy
    opts_rail_state --> opts_sim
    opts_repaints --> opts_bevy
    opts_repaints --> opts_core
    opts_repaints --> opts_importer
    opts_repaints --> opts_model
    opts_repaints --> opts_new_game_types
    opts_repaints --> opts_steam
    opts_road_surf --> opts_model
    opts_scene_trace --> opts_bevy_core
    opts_session_vehicles --> opts_bevy
    opts_session_vehicles --> opts_core
    opts_session_vehicles --> opts_sim
    opts_session_vehicles --> opts_world_stats
    opts_settings_io --> opts_game_state
    opts_shell_calendar --> opts_bevy
    opts_shell_calendar --> opts_gui
    opts_shell_dialog --> opts_bevy
    opts_shell_dialog --> opts_gui
    opts_shell_keys --> opts_shell_keys_help
    opts_shell_nav --> opts_bevy
    opts_shell_nav --> opts_game_state
    opts_shell_nav --> opts_gui
    opts_shell_nav --> opts_shell_icons
    opts_shell_nav --> opts_shell_keys
    opts_sim --> opts_model
    opts_sim --> opts_sim_passengers
    opts_sim --> opts_sim_pedestrian
    opts_sim --> opts_sim_powertrain
    opts_sim --> opts_sim_rail
    opts_sim --> opts_sim_script
    opts_sim_passengers --> opts_sim_passenger_model
    opts_sim_pedestrian --> opts_core
    opts_sim_pedestrian --> opts_model
    opts_sim_pedestrian --> opts_types
    opts_sim_rail --> opts_sim_pedestrian
    opts_sim_script --> opts_importer
    opts_sim_script --> opts_model
    opts_spatial_zones --> opts_bevy_core
    opts_spatial_zones --> opts_spatial_zones_core
    opts_spatial_zones_core --> opts_spatial_zones_model
    opts_steam --> opts_vdf
    opts_terrain_core --> opts_model
    opts_terrain_core --> opts_types
    opts_theme_files --> opts_gui
    opts_tile_loading --> opts_game_state
    opts_tile_loading --> opts_hardware
    opts_tile_loading --> opts_stream_budget
    opts_tools --> opts_core
    opts_tools --> opts_hardware
    opts_tools --> opts_l10n
    opts_traffic --> opts_car_following
    opts_traffic --> opts_signals
    opts_traffic --> opts_traffic_lanes
    opts_traffic --> opts_traffic_weather
    opts_traffic --> opts_types
    opts_traffic --> opts_vehicle_traits
    opts_traffic_lanes --> opts_car_following
    opts_traffic_lanes --> opts_signals
    opts_traffic_lanes --> opts_traffic_density
    opts_traffic_lanes --> opts_types
    opts_traffic_schedule --> opts_core
    opts_traffic_weather --> opts_car_following
    opts_tree_foliage --> opts_model
    opts_vbl --> opts_audio_curves
    opts_vbl --> opts_script_lang
    opts_vehicle_script_texture --> opts_bevy
    opts_vehicle_script_texture --> opts_core
    opts_vehicle_traits --> opts_car_following
    opts_world_load --> opts_app_args
    opts_world_load --> opts_attachments
    opts_world_load --> opts_bevy
    opts_world_load --> opts_catalogue_service
    opts_world_load --> opts_collision
    opts_world_load --> opts_consist_plan
    opts_world_load --> opts_core
    opts_world_load --> opts_fleet_number
    opts_world_load --> opts_game_state
    opts_world_load --> opts_gui
    opts_world_load --> opts_holidays
    opts_world_load --> opts_hud_keys
    opts_world_load --> opts_importer
    opts_world_load -.->|diagnostics| opts_logging
    opts_world_load --> opts_mesh_dir
    opts_world_load --> opts_model
    opts_world_load --> opts_new_game_types
    opts_world_load --> opts_passenger_spec
    opts_world_load --> opts_pedestrian_rules
    opts_world_load --> opts_repaints
    opts_world_load --> opts_road_surf
    opts_world_load --> opts_scripted_drive
    opts_world_load --> opts_shell_keys
    opts_world_load --> opts_sim
    opts_world_load --> opts_steam
    opts_world_load --> opts_stream_budget
    opts_world_load --> opts_tile_loading
    opts_world_load --> opts_traffic
    opts_world_load --> opts_traffic_schedule
    opts_world_load --> opts_tree_foliage
    opts_world_load --> opts_vehicle_script_texture
    opts_world_load --> opts_world_session
    opts_world_load --> opts_world_stats
    opts_world_session --> opts_bevy
    opts_world_stats --> opts_bevy
    opts_world_stats --> opts_core
```

---

## 📋 Crate Directory & Inventory

| Crate | Layer | Purpose | Dependencies (Internal) | Depended By | Engine Coupling |
| :--- | :---: | :--- | :--- | :--- | :---: |
| **`opts-logging`** | L0 | Structured diagnostics, subsystem log files, rotation, panic hook | *None* | `opts-bevy`, `opts-game`, `opts-world-load` | Pure Rust |
| **`opts-debugging`** | L0 | Runtime debugging toolkit: invariant macros checked in debug builds (`invariants` feature turns them on everywhere) | *None* | `opts-bevy`, `opts-cli`, `opts-game` | Pure Rust |
| **`opts-cli`** | L0 | Control-protocol types and the command-line client that remote-controls a running game | `opts-debugging` | `opts-app-args`, `opts-bevy`, `opts-game` | Pure Rust |
| **`opts-collision`** | L0 | Planar oriented-box collision: separating-axis contact, velocity response and a spatial grid | *None* | `opts-game`, `opts-ground-height`, `opts-world-load` | Pure Rust |
| **`opts-hud-keys`** | L0 | HUD message key tables (split out of `opts-game`, OPTS-062 stage 1; [issue](../../planning/issues/tasks/OPTS-062-split-opts-game.md)) | *None* | `opts-game`, `opts-game-state`, `opts-world-load` | Pure Rust |
| **`opts-shell-keys`** | L0 | Shell message key tables and their group modules (split out of `opts-game`, OPTS-062 stage 1); facade over `opts-shell-keys-help` (OPTS-091) | `opts-shell-keys-help` | `opts-game`, `opts-notification`, `opts-shell-nav`, `opts-world-load` | Pure Rust |
| **`opts-shell-keys-help`** | L0 | Help overlay message key table and the `keys!` macro (split out of `opts-shell-keys`, OPTS-091 stage 1) | *None* | `opts-shell-keys` | Pure Rust |
| **`opts-minimap-zoom-canvas`** | L0 | Mini map speed zoom filter and the RGBA8 pixel canvas (split out of `opts-game`, OPTS-062 stage 1) | *None* | `opts-game` | Pure Rust |
| **`opts-save-error`** | L0 | Save container error type (split out of `opts-game`, OPTS-062 stage 1) | *None* | `opts-game` | Pure Rust |
| **`opts-load-problem`** | L0 | Load problem type and its severity table (split out of `opts-game`, OPTS-062 stage 1) | *None* | `opts-game` | Pure Rust |
| **`opts-vehicle-gears`** | L0 | AI engine RPM and gear model of the vehicle sound stream (split out of `opts-game`, OPTS-062 stage 1) | *None* | `opts-game` | Pure Rust |
| **`opts-types`** | L1 | Shared geometry, tile-grid maths and the spline height profile both the legacy readers and the native model need ([ADR-0014](../adr/0014-data-model-separation.md)) | *None* | `opts-bevy`, `opts-catalogue`, `opts-model`, `opts-omsi-map`, `opts-omsi-reader`, `opts-omsi-scenery`, `opts-sim-pedestrian`, `opts-terrain-core`, `opts-traffic`, `opts-traffic-lanes` | Pure Rust |
| **`opts-l10n`** | L1 | Localisation without the engine: Fluent-subset parser, language packs, checks, JSON interchange | *None* | `opts-core`, `opts-game`, `opts-gui`, `opts-tools` | Pure Rust |
| **`opts-omsi`** | L1 | Facade over the OMSI reader crates (`opts-omsi-text`, `-binary`, `-vehicles`, `-map`, `-scenery`): re-exports them at the old `opts_omsi::formats::...` paths, so callers are unchanged ([plan](../../dev/crate-split-omsi.md)); a leaf adapter | `opts-omsi-binary`, `opts-omsi-map`, `opts-omsi-scenery`, `opts-omsi-text`, `opts-omsi-vehicles`, `opts-wav` | `opts-core`, `opts-importer` | Pure Rust |
| **`opts-omsi-reader`** | L1 | Base of every OMSI reader (OPTS-109 stage 1): install-relative path resolution (backslash and slash equivalent, case-insensitive, no escape above the root) and reading a resolved file into bytes, with one error type; no decoding, no format knowledge, no Bevy | `opts-types` | `opts-importer`, `opts-omsi-scan` | Pure Rust (external: `thiserror`) |
| **`opts-omsi-binary`** | L1 | OMSI binary mesh readers (`.o3d`, `.x`) split out of `opts-omsi` ([plan](../../dev/crate-split-omsi.md)); bounds-checked byte cursor in `cursor` (OPTS-109 stage 3); parses byte slices and reads no files, so it does not depend on `opts-omsi-reader`; its `formats::text` re-export still comes from `opts-omsi-text` ([ADR-0016](../adr/0016-omsi-reader-foundation.md)) | `opts-omsi-text` | `opts-omsi`, `opts-omsi-rdy`, `opts-omsi-rra`, `opts-omsi-scenery` | Pure Rust |
| **`opts-omsi-vehicles`** | L1 | OMSI vehicle readers (`.bus`, `model.cfg`, `paths.cfg`, `.hof`, script textures), the setvar catalogue and the `.sco` light reader, split out of `opts-omsi` ([plan](../../dev/crate-split-omsi.md)) | `opts-omsi-text`, `opts-script-canvas` | `opts-omsi`, `opts-omsi-scenery` | Pure Rust |
| **`opts-script-canvas`** | L1 | The OMSI script texture canvas (`[scripttexture]`) split out of `opts-omsi-vehicles` (S13 step C, M-0177): the `ScriptTextureCanvas` trait, the neutral glyph input `GlyphCells` that `text_out` takes instead of a parser font, and the in-memory RGBA8 canvas `CpuScriptTexture`; `load_tex_bytes` decodes bytes only, the caller reads the file | *None* | `opts-omsi-vehicles` (re-exported at the old `formats::vehicles::script_texture` and `opts_core::formats::script_texture` paths) | Pure Rust (external: `image`) |
| **`opts-omsi-map`** | L1 | OMSI map readers and writers (`global.cfg`, `tile_*.map`, `.map.terrain`, `.water`, OSN times) and the `chrono` overlay, split out of `opts-omsi` ([plan](../../dev/crate-split-omsi.md)) | `opts-omsi-ailist`, `opts-omsi-text`, `opts-types` | `opts-omsi` | Pure Rust |
| **`opts-omsi-ailist`** | L1 | Legacy AI lists: the `[ailist]` vehicle table and the `[aigroup]` groups that index it (`docs/src/formats/map/lists.md`, "Legacy syntax"), with the `AiEntry` and `AiGroup` types, split out of `opts-omsi-map` (OPTS-072) so the legacy reader has its own budget | *None* | `opts-omsi-map` | Pure Rust |
| **`opts-holidays`** | L1 | The holiday calendar of a map: `Holidays.txt` (public holidays and school holiday periods), read from the decoded text (`docs/src/formats/map/lists.md`) | *None* | `opts-world-load` | Pure Rust |
| **`opts-passenger-spec`** | L2 | The passenger files as the simulation's specs: pure conversions from `passengercabin.cfg`, `paths.cfg` and `.otp` to `opts-sim` specs (split out of `opts-game`, OPTS-064) | `opts-core`, `opts-sim` | `opts-game`, `opts-world-load` | Pure Rust |
| **`opts-pedestrian-rules`** | L2 | Rules for the walkers of the footpath network: crossing gates, separation and level of detail, read through the public API of the walker model (split out as OPTS-076) | `opts-signals`, `opts-sim-pedestrian` | `opts-world-load` | Pure Rust |
| **`opts-omsi-rdy`** | L1 | Reader for the `.rdy` cached terrain meshes (8,198 files in the 2026-11-29 re-count; the `.o3d` container, parsed by `opts-omsi-binary`; spec `docs/src/formats/text/misc-types.md`; OPTS-110) | `opts-omsi-binary` | *None* | Pure Rust |
| **`opts-omsi-rra`** | L1 | Reader for the `.rra` files (74 files in three families; spec `docs/src/formats/text/misc-types.md`; OPTS-111) | `opts-omsi-binary`, `opts-omsi-scan` | *None* | Pure Rust |
| **`opts-omsi-ocu`** | L1 | Reader for the `.ocu` keyword-block lists (9 files; spec `docs/src/formats/text/misc-types.md`; OPTS-112) | `opts-omsi-scan` | *None* | Pure Rust |
| **`opts-omsi-amf`** | L1 | Reader for the `.amf` add-on manifests (43 files; spec `docs/src/formats/text/misc-types.md`; OPTS-113): a `KEY=value` header and `[requires]`/`[uninstall]`/`[feedback]` blocks | `opts-omsi-scan` | *None* | Pure Rust |
| **`opts-omsi-oop`** | L1 | Reader for the `.oop` keyword-block files (75 files; spec `docs/src/formats/text/misc-types.md`; OPTS-114) | `opts-omsi-scan` | *None* | Pure Rust |
| **`opts-omsi-olf`** | L1 | Reader for the `.olf` language string tables (42 files; spec `docs/src/formats/text/misc-types.md`; OPTS-115) | *None* | *None* | Pure Rust |
| **`opts-omsi-html`** | L1 | Structural reader for the `.html` pages (1,318 files; spec `docs/src/formats/html.md`; OPTS-116) | *None* | *None* | Pure Rust |
| **`opts-omsi-kyb`** | L1 | Reader for the `.kyb` key-name tables (2 files; spec `docs/src/formats/kyb.md`; OPTS-117; line-based) | `opts-omsi-scan` | *None* | Pure Rust |
| **`opts-omsi-off`** | L1 | Reader for the `.off` keyword-block item lists (7 files on 2026-11-29; spec `docs/src/formats/off.md`; OPTS-118) | `opts-omsi-scan` | *None* | Pure Rust |
| **`opts-omsi-xsli`** | L1 | XML reader for the `.xsli` spline project files (5 files; spec `docs/src/formats/xsli.md`; OPTS-119) | `thiserror` | *None* | Pure Rust |
| **`opts-omsi-itx`** | L1 | Line-based reader for the `.itx` texture download lists (10 files; spec `docs/src/formats/itx.md`; OPTS-120) | `thiserror` | *None* | Pure Rust |
| **`opts-omsi-ipr`** | L1 | Line-based reader for the `.ipr` HTTP-date files (10 files; spec `docs/src/formats/ipr.md`; OPTS-121) | `thiserror` | *None* | Pure Rust |
| **`opts-omsi-kennz`** | L1 | Reader for the `.kennz` line-record files (2 files, byte-identical; spec `docs/src/formats/kennz.md`; OPTS-122) | *None* | *None* | Pure Rust |
| **`opts-omsi-sichtbar`** | L1 | Reader for the `.sichtbar` and `.unsichtbar` keyword-block splines (6 files; spec `docs/src/formats/sichtbar.md`; OPTS-123) | `opts-omsi-scan` | *None* | Pure Rust |
| **`opts-omsi-dat`** | L1 | Star-table reader for `helper/stars.dat` (5 `.dat` files in the install, 1 OMSI-owned; spec `docs/src/formats/dat.md`; OPTS-124) | `thiserror` | *None* | Pure Rust |
| **`opts-omsi-scenery`** | L1 | OMSI scenery readers (`.sco`, `.sli`, crossings) and the train consist reader, split out of `opts-omsi` ([plan](../../dev/crate-split-omsi.md)) | `opts-omsi-binary`, `opts-omsi-text`, `opts-omsi-vehicles`, `opts-types` | `opts-omsi` | Pure Rust |
| **`opts-omsi-text`** | L1 | OMSI text readers: the text-only parsers (`.cfg`, `.cti`, `.oft`, `.org`) split out of `opts-omsi` ([plan](../../dev/crate-split-omsi.md)); re-exports the scanner, the timetable, the weather and the sound readers as `formats::text`, `formats::timetable`, `formats::weather` and `formats::sound` | `opts-omsi-scan`, `opts-omsi-sound`, `opts-omsi-timetable`, `opts-omsi-weather` | `opts-omsi`, `opts-omsi-binary`, `opts-omsi-map`, `opts-omsi-scenery`, `opts-omsi-vehicles` | Pure Rust |
| **`opts-omsi-scan`** | L1 | OMSI keyword-block scanner: text decoding, the `[keyword]` block scan and the positional value parsers, split out of `opts-omsi-text` (OPTS-087 stage 0; [plan](../../planning/issues/epics/OPTS-087-epic-split-opts-omsi-text.md)); reads a text file through the base (`read_text_resolved`, OPTS-109 stage 2) | `opts-omsi-reader` | `opts-omsi-amf`, `opts-omsi-kyb`, `opts-omsi-ocu`, `opts-omsi-off`, `opts-omsi-oop`, `opts-omsi-rra`, `opts-omsi-sichtbar`, `opts-omsi-text`, `opts-omsi-timetable`, `opts-omsi-weather` | Pure Rust (external: `glam`) |
| **`opts-omsi-timetable`** | L1 | OMSI timetable readers (`Busstops.cfg`, `.ttp`, `.ttl`, `.ttr`) and the timetable query model, split out of `opts-omsi-text` (OPTS-087 stage 1; [plan](../../planning/issues/epics/OPTS-087-epic-split-opts-omsi-text.md)) | `opts-omsi-scan` | `opts-omsi-text` | Pure Rust |
| **`opts-omsi-weather`** | L1 | OMSI weather readers (`.owt` presets, `clouds.cfg`, `.dsc` names) and the weather folder loader, split out of `opts-omsi-text` (OPTS-087 stage 2; [plan](../../planning/issues/epics/OPTS-087-epic-split-opts-omsi-text.md)) | `opts-omsi-scan` | `opts-omsi-text` | Pure Rust |
| **`opts-omsi-sound`** | L1 | OMSI sound configuration reader (`sound.cfg`: `[sound]`, `[loopsound]`, modifiers and volume curves), split out of `opts-omsi-text` (OPTS-087 stage 2; [plan](../../planning/issues/epics/OPTS-087-epic-split-opts-omsi-text.md)) | *None* | `opts-omsi-text` | Pure Rust |
| **`opts-gltf-rules`** | L1 | Pure checks of a Blender-exported `.glb` for the OPTS importer: bounds, pivot, footprint, exact counts and class budgets (OPTS-213, strategy S7 of the Blender toolkit); reads the JSON chunk from caller bytes | *None* | *None* | Pure Rust |
| **`opts-wav`** | L1 | RIFF/WAVE sound decoder (PCM 8/16/24 bit, IEEE float 32 bit) to interleaved `f32` samples (split out of `opts-omsi`, M-0117 budget room; [plan](../../dev/crate-split-weather.md)) | *None* | `opts-omsi` | Pure Rust |
| **`opts-vdf`** | L1 | Valve KeyValues (VDF) text parser for Steam library and app manifest files (split out of `opts-game`, OPTS-034 budget room; [plan](../../dev/crate-split-game.md)) | *None* | `opts-steam` | Pure Rust |
| **`opts-steam`** | L1 | Steam library and OMSI 2 install discovery: reads `libraryfolders.vdf` and the app manifests through `opts-vdf` (split out of `opts-game`, OPTS-034 budget room; [plan](../../dev/crate-split-steam.md)) | `opts-vdf` | `opts-catalogue-service`, `opts-game`, `opts-repaints`, `opts-world-load` | Pure Rust |
| **`opts-position-tag`** | L1 | Player position text for log messages (tile, local and world coordinates; split out of `opts-bevy`, M-0122) | *None* | `opts-bevy` | Pure Rust |
| **`opts-model`** | L1 | The native content model and its TOML form (stubs: `VehicleDefinition`, `ContentSource`) | `opts-types` | `opts-benchmark`, `opts-bevy`, `opts-catalogue`, `opts-edit`, `opts-game`, `opts-ground-height`, `opts-importer`, `opts-mesh-dir`, `opts-repaints`, `opts-road-surf`, `opts-sim`, `opts-sim-pedestrian`, `opts-sim-script`, `opts-terrain-core`, `opts-tree-foliage`, `opts-world-load` | Pure Rust |
| **`opts-script-lang`** | L2 | Language service of the OPTS scripting language (M-0202, OPTS-220): lexer with spans, parser for the first slice, diagnostics with file, line, column and code | *None* | `opts-vbl` | Pure Rust (external: `thiserror`) |
| **`opts-vbl`** | L2 | Pure-Rust Vehicle Behaviour Language (VBL) front-end (M-0207, `D-P23-2`): parses `.vbl`, lowers SI/transit units, and compiles directly to `opts-script-lang` bytecode | `opts-audio-curves`, `opts-script-lang` | `opts-catalogue` | Pure Rust (external: `thiserror`) |
| **`opts-edit`** | L2 | The editor's document layer: native tile documents, moves with undo, the native load and the atomic save (file access only in `io`); no Bevy (M-0051, sprint 2) | `opts-model`, `thiserror` | *None* | Pure Rust |
| **`opts-challenge-model`** | L1 | The challenge model of M-0172: rules, challenge, run events and the result, split out of `opts-challenge` (OPTS-089) | *None* | `opts-challenge`, `opts-challenge-scorer` | Pure Rust |
| **`opts-importer`** | L1 | Turns legacy OMSI content into the native model; the only crate that knows both | `opts-model`, `opts-omsi`, `opts-omsi-reader` | `opts-attachments`, `opts-benchmark`, `opts-bevy`, `opts-catalogue`, `opts-repaints`, `opts-sim-script`, `opts-world-load` | Pure Rust |
| **`opts-core`** | L1 | Temporary facade: re-exports `opts-omsi` and `opts-l10n` at the old paths until the last consumer is migrated | `opts-l10n`, `opts-omsi` | `opts-benchmark`, `opts-bevy`, `opts-catalogue`, `opts-fleet-number`, `opts-game`, `opts-mesh-dir`, `opts-road-surf`, `opts-sim`, `opts-tools`, `opts-traffic` | Pure Rust |
| **`opts-sim`** | L2 | Vehicle dynamics, articulated-segment kinematics, pedestrians, OMSI script VM | `opts-core` | `opts-benchmark`, `opts-bevy`, `opts-exhaust`, `opts-game` | Pure Rust |
| **`opts-sim-script`** | L2 | The OMSI script engine: compiler and stack machine of the `.osc` scripts, split out of `opts-sim` (OPTS-066) and re-exported as `opts_sim::script` | `opts-importer`, `opts-model` | `opts-sim` | Pure Rust |
| **`opts-traffic`** | L2 | AI road traffic: agents, lane changes, course and right of way; the lane graph is in `opts-traffic-lanes` (OPTS-085) | `opts-car-following`, `opts-core`, `opts-traffic-lanes`, `opts-vehicle-traits`, `opts-signals`, `opts-traffic-weather` | `opts-bevy`, `opts-game` | Pure Rust |
| **`opts-traffic-lanes`** | L2 | The lane graph of AI traffic (lanes, geometry, conflict zones, neighbour lanes, indicator state, course path lookup), split out of `opts-traffic` (OPTS-085); the density model is in `opts-traffic-density` (OPTS-093) | `opts-car-following`, `opts-signals`, `opts-traffic-density`, `opts-types` | `opts-traffic` | Pure Rust |
| **`opts-traffic-density`** | L2 | The lane density model of AI traffic (density curves, per-lane vehicle-group densities) and its deterministic rng, split out of `opts-traffic-lanes` (OPTS-093) | *None* | `opts-traffic-lanes` | Pure Rust |
| **`opts-car-following`** | L2 | The Intelligent Driver Model car-following law, vehicle classes and driver parameters, split from `opts-traffic` ([plan](../../dev/crate-split-traffic.md)) | *None* | `opts-traffic`, `opts-vehicle-traits`, `opts-traffic-weather` | Pure Rust |
| **`opts-vehicle-traits`** | L2 | Traffic traits of a vehicle type (class, length, mass, drive and brake force) mapped onto the car-following driver parameters, split out of `opts-traffic` (crate split, M-0103) | `opts-car-following` | `opts-traffic` | Pure Rust |
| **`opts-signals`** | L2 | Traffic-light programs and the aspect each instant shows to a vehicle, split out of `opts-traffic` (crate split, M-0103) | *None* | `opts-pedestrian-rules`, `opts-traffic`, `opts-traffic-lanes` | Pure Rust |
| **`opts-scripted-drive`** | L2 | The near-vehicle drive (M-0103): the desired acceleration as script pedals, and the script's wheel torque and brake force back as an acceleration | *None* | `opts-world-load` | Pure Rust |
| **`opts-scene-trace`** | L2 | The scene trace: records, filters and the trace store of what is under the camera, split out of `opts-bevy` (crate split) | `opts-bevy-core` | `opts-bevy` | Bevy |
| **`opts-spatial-zones`** | L2 | Spatial zones (ceilings, tunnels) with their sampling, tracking and overlays, split out of `opts-bevy` (crate split); the tracker and sample gate are re-exported from `opts-spatial-zones-core` (OPTS-092) | `opts-bevy-core`, `opts-spatial-zones-core` | `opts-bevy` | Bevy |
| **`opts-spatial-zones-core`** | L2 | The Bevy-free membership logic of the spatial zones: the hysteresis tracker, the 10 Hz sample gate and the membership step, split out of `opts-spatial-zones` (OPTS-092); the zone data is re-exported from `opts-spatial-zones-model` | `opts-spatial-zones-model` | `opts-spatial-zones` | Pure Rust |
| **`opts-spatial-zones-model`** | L2 | The Bevy-free zone data of the spatial zones: the zone model, the covered-section (ceiling) rule, the tile bookkeeping, the overlay geometry and the `zones.query` payload, split out of `opts-spatial-zones-core` (OPTS-092) | *None* | `opts-spatial-zones-core` | Pure Rust |
| **`opts-terrain-core`** | L2 | The Bevy-free terrain core: the tile height grid and its height function, the carve under the drawn ground, the alignment of the terrain to the surface edges, the terrain shaped to aligned splines, the ground-elevation query and the centreline pose of a placed spline; split out of `opts-bevy` (OPTS-126 stage 1) | `opts-model`, `opts-types` | `opts-bevy` | Pure Rust |
| **`opts-challenge`** | L2 | Facade over `opts-challenge-model` and `opts-challenge-scorer`: re-exports them at the old paths (OPTS-089) | `opts-challenge-model`, `opts-challenge-scorer` | *None* | Pure Rust |
| **`opts-challenge-scorer`** | L2 | The scorer of M-0172: applies run events to a challenge and produces its result, split out of `opts-challenge` (OPTS-089) | `opts-challenge-model` (external: `tracing`) | `opts-challenge` | Pure Rust |
| **`opts-stream-budget`** | L2 | Tile-streaming frame budget and prioritisation (M-0089): wanted and evictable tiles, spreading and motion policy, split out of `opts-game` (crate split) | *None* | `opts-game`, `opts-tile-loading`, `opts-world-load` | Pure Rust |
| **`opts-traffic-weather`** | L2 | Weather for AI drivers: grip and fog visibility change the car-following parameters, split out of `opts-traffic` (M-0117) | `opts-car-following` | `opts-traffic` | Pure Rust |
| **`opts-world-stats`** | L2 | Counters, positions and camera setup of the loaded world, split out of `opts-game` omsi_world (OPTS-067 stage 1) | `opts-bevy`, `opts-core` | `opts-session-vehicles`, `opts-world-load` | Bevy Engine |
| **`opts-world-load`** | L3 | The in-progress world load (OPTS-067 stage 1, OPTS-064 chain 3): `WorldLoadJob` and the closure it reaches, moved out of `opts-game` omsi_world in one atomic change; does not compile until the compile-fix phase | `opts-app-args`, `opts-attachments`, `opts-bevy`, `opts-catalogue-service`, `opts-collision`, `opts-consist-plan`, `opts-core`, `opts-fleet-number`, `opts-game-state`, `opts-gui`, `opts-holidays`, `opts-hud-keys`, `opts-importer`, `opts-logging`, `opts-mesh-dir`, `opts-model`, `opts-new-game-types`, `opts-passenger-spec`, `opts-pedestrian-rules`, `opts-repaints`, `opts-road-surf`, `opts-scripted-drive`, `opts-shell-keys`, `opts-sim`, `opts-steam`, `opts-stream-budget`, `opts-tile-loading`, `opts-traffic`, `opts-traffic-schedule`, `opts-tree-foliage`, `opts-vehicle-script-texture`, `opts-world-session`, `opts-world-stats` | `opts-game` | Bevy Engine |
| **`opts-vehicle-script-texture`** | L2 | Vehicle script texture canvases, colour maps and the per-frame GPU upload, split out of `opts-game` omsi_world (OPTS-067 stage 1) | `opts-bevy`, `opts-core` | `opts-world-load` | Bevy Engine |
| **`opts-kinematic`** | L2 | Cheap kinematic acceleration of an AI vehicle from its measured drive torque over speed; the run-up law shared with the script census in `opts-sim` examples (M-0103) | *None* | *None* | Pure Rust |
| **`opts-sim-passengers`** | L2 | The passengers of a vehicle: boarding through open doors, tickets, seats and standing places, getting off (split out of `opts-sim`, OPTS-066 stage 1; [epic](../../planning/issues/epics/OPTS-066-epic-split-opts-sim.md)) | `opts-sim-passenger-model` | `opts-sim` | Pure Rust |
| **`opts-sim-passenger-model`** | L2 | The passenger model's data (cabin, paths, ticket types), the path graph of a cabin and the random source, split out of `opts-sim-passengers` (OPTS-086 stage 1); re-exported by `opts-sim-passengers` | *None* | `opts-sim-passengers` | Pure Rust |
| **`opts-sim`** | L2 | Vehicle dynamics, articulated-segment kinematics, pedestrians, OMSI script VM | `opts-core`, `opts-sim-passengers` | `opts-benchmark`, `opts-bevy`, `opts-exhaust`, `opts-game` | Pure Rust |
| **`opts-core`** | L1 | Temporary facade: re-exports `opts-omsi` and `opts-l10n` at the old paths until the last consumer is migrated | `opts-l10n`, `opts-omsi` | `opts-attachments`, `opts-benchmark`, `opts-bevy`, `opts-consist-plan`, `opts-fleet-number`, `opts-game`, `opts-ground-height`, `opts-passenger-spec`, `opts-repaints`, `opts-session-vehicles`, `opts-sim-pedestrian`, `opts-tools`, `opts-traffic-schedule`, `opts-vehicle-script-texture`, `opts-world-load`, `opts-world-stats` | Pure Rust |
| **`opts-sim`** | L2 | Vehicle dynamics, articulated-segment kinematics, OMSI script VM; pedestrians are re-exported from `opts-sim-pedestrian`, rail vehicles from `opts-sim-rail` | `opts-model`, `opts-sim-passengers`, `opts-sim-pedestrian`, `opts-sim-powertrain`, `opts-sim-rail`, `opts-sim-script` | `opts-benchmark`, `opts-bevy`, `opts-exhaust`, `opts-game`, `opts-passenger-spec`, `opts-rail-state`, `opts-session-vehicles`, `opts-world-load` | Pure Rust |
| **`opts-sim-pedestrian`** | L2 | Pedestrian model: footpath lanes from splines and objects, the lane network, walkers and the gait, split out of `opts-sim` (OPTS-066, stage 2) | `opts-core`, `opts-model`, `opts-types` | `opts-pedestrian-rules`, `opts-sim`, `opts-sim-rail` | Pure Rust |
| **`opts-sim-powertrain`** | L2 | Electric drive as a pure model: traction battery, inverter, permanent-magnet motor and brake blending ([decision 0102](../../decisions/0102-electric-drive-first-hybrid-bus.md), OPTS-363); `opts-sim` wires it into a vehicle | *None* (external: `serde`, `thiserror`) | `opts-sim` | Pure Rust |
| **`opts-sim-rail`** | L2 | Rail-bound vehicles: trains on the track network, bogie poses, longitudinal dynamics and track switches, split out of `opts-sim` (OPTS-093); re-exported by `opts-sim` as `opts_sim::rail` | `opts-sim-pedestrian` (external: `glam`) | `opts-sim` | Pure Rust |
| **`opts-traffic`** | L2 | AI road traffic: agents, lane changes, course and right of way; the lane graph is in `opts-traffic-lanes` (OPTS-085) | `opts-car-following`, `opts-signals`, `opts-traffic-lanes`, `opts-traffic-weather`, `opts-types`, `opts-vehicle-traits` | `opts-benchmark`, `opts-bevy`, `opts-game`, `opts-world-load` | Pure Rust |
| **`opts-car-following`** | L2 | The Intelligent Driver Model car-following law, vehicle classes and driver parameters, split from `opts-traffic` ([plan](../../dev/crate-split-traffic.md)) | *None* | `opts-traffic`, `opts-traffic-lanes`, `opts-traffic-weather`, `opts-vehicle-traits` | Pure Rust |
| **`opts-audio`** | L2 | Sound engine: decoded clips, emitters, the voice budget and the distance fade, split out of `opts-bevy` (crate split); the gain curves are re-exported from `opts-audio-curves` (OPTS-088) | `opts-audio-curves`, `opts-bevy-core`, `opts-main-camera` | `opts-bevy` | Bevy |
| **`opts-audio-curves`** | L2 | Gain curves of the sound engine: the distance fade, decibel and percent gains and the semitone speed factor, split out of `opts-audio` (OPTS-088) | *None* | `opts-audio`, `opts-vbl` | Pure Rust |
| **`opts-light-quality`** | L2 | Lighting quality: the effective light state, the fallback ladder and the automatic frame-time governor, split out of `opts-bevy` (crate split) | `opts-bevy-core`, `opts-light-quality-core` | `opts-bevy` | Bevy |
| **`opts-light-quality-core`** | L2 | The Bevy-free part of the lighting quality: the shafts, light mode and bloom levels with their names and parsers, split out of `opts-light-quality` (OPTS-090) | *None* | `opts-bevy`, `opts-light-quality` | Pure Rust |
| **`opts-main-camera`** | L2 | The `MainCamera` marker, the one camera that shows the player's view, split out of `opts-bevy` so that `opts-audio` can query it (crate split) | `opts-bevy-core` | `opts-audio`, `opts-bevy` | Bevy |
| **`opts-catalogue`** | L2 | Scans an installation into a map/vehicle catalogue | `opts-importer`, `opts-model`, `opts-types`, `opts-vbl` | `opts-benchmark`, `opts-catalogue-service`, `opts-game` | Pure Rust |
| **`opts-theme-files`** | L2 | RON theme files in the configuration folder: discovery and loading through the contrast checker of `opts-gui` (split out of `opts-game`, OPTS-034 budget room; [plan](../../dev/crate-split-theme.md)) | `opts-gui` | `opts-game` | Pure Rust (external: `directories`) |
| **`opts-gui`** | L2 | Material Design 3 UI widget library and theme tokens | `opts-l10n` | `opts-bevy`, `opts-game`, `opts-game-state`, `opts-theme-files` | Bevy UI |
| **`opts-gui`** | L2 | Material Design 3 UI widget library and theme tokens | `opts-l10n` | `opts-bevy`, `opts-game`, `opts-shell-calendar`, `opts-shell-dialog`, `opts-theme-files` | Bevy UI |
| **`opts-debounce`** | L0 | Trailing debounce of file-change events for the hot-reload watcher (split out of `opts-bevy`, M-0117 budget room; [plan](../../dev/crate-split-weather.md)) | *None* | `opts-bevy` | Pure Rust |
| **`opts-map-advice`** | L0 | Map load profile and the heuristic advice engine: pure thresholds, no engine dependency (split out of `opts-game`, [plan](../../dev/crate-split-advice.md)) | *None* | `opts-game` | Pure Rust |
| **`opts-shell-icons`** | L0 | Material Icons codepoints used by the shell (split out of `opts-game`, OPTS-068 stage 1) | *None* | `opts-game`, `opts-shell-nav` | Pure Rust |
| **`opts-hardware`** | L0 | Privacy-respecting hardware capability probe and default recommendations ([charter](hardware-probe.md)): no network, no identifiers, Linux/macOS/Windows | *None* (external: `sysinfo`) | `opts-game`, `opts-tile-loading`, `opts-tools` | Pure Rust |
| **`opts-bevy`** | L2 | Bevy loaders, materials, coordinates, vehicle/script/articulation bridges, control server, hot reload | `opts-cli`, `opts-core`, `opts-debounce`, `opts-gui`, `opts-logging`, `opts-position-tag`, `opts-scene-trace`, `opts-spatial-zones`, `opts-sim`, `opts-traffic` | `opts-benchmark`, `opts-exhaust`, `opts-game` | Bevy Engine |
| **`opts-bevy`** | L2 | Bevy loaders, materials, coordinates, vehicle/script/articulation bridges, control server, hot reload | `opts-audio`, `opts-cli`, `opts-core`, `opts-debounce`, `opts-gui`, `opts-light-quality`, `opts-light-quality-core`, `opts-logging`, `opts-main-camera`, `opts-position-tag`, `opts-scene-trace`, `opts-sim`, `opts-spatial-zones`, `opts-traffic` | `opts-benchmark`, `opts-exhaust`, `opts-game` | Bevy Engine |
| **`opts-bevy-core`** | L2 | Lower Bevy facade (OPTS-127, owner option (a), 2026-11-30): the Bevy re-export the leaf crates import through, and the `IsResource` registration helper for hand-written resource impls; depends on no workspace crate | *None* | `opts-bevy`, `opts-bevy-bus-stops`, `opts-bevy-ground`, `opts-bevy-instancing`, `opts-bevy-moon-material`, `opts-bevy-texture-sentinel`, `opts-main-camera`, `opts-scene-trace`, `opts-audio`, `opts-light-quality`, `opts-spatial-zones` | Bevy Engine |
| **`opts-bevy-bus-stops`** | L2 | Bus stop marker component of the map objects tagged `[busstop]` (split out of `opts-bevy`, OPTS-065 stage 2) | `opts-bevy-core` | `opts-bevy` | Bevy Engine |
| **`opts-bevy-ground`** | L2 | Ground texture CPU images: decoding, block-compressed texels, wrap sampling and tile ground composition (split out of `opts-bevy`, OPTS-065 stage 2) | `opts-bevy-core` | `opts-benchmark`, `opts-bevy` | Bevy Engine |
| **`opts-bevy-instancing`** | L2 | Mesh instancing layers (dedupe and static merge, `OPTS_INSTANCING` and the setting `graphics.static_merging`) and the `render.stats` diagnostics (split out of `opts-bevy`, OPTS-065 stage 2) | `opts-bevy-core` | `opts-bevy` | Bevy Engine |
| **`opts-bevy-moon-material`** | L2 | Moon disc material: the moon photograph with its phase terminator, and its shader (split out of `opts-bevy`, OPTS-065 stage 2) | `opts-bevy-core` | `opts-bevy` | Bevy Engine |
| **`opts-bevy-season`** | L2 | Season state of the scenery: half-year variables, snow cover and the season texture folders (split out of `opts-bevy`, OPTS-065 stage 2) | *None* | `opts-bevy` | Pure Rust |
| **`opts-bevy-texture-sentinel`** | L2 | Benchmark-only missing-texture sentinel material (split out of `opts-bevy`, OPTS-065 stage 2) | `opts-bevy-core` | `opts-bevy` | Bevy Engine |
| **`opts-bevy`** | L2 | Bevy loaders, materials, coordinates, vehicle/script/articulation bridges, control server, hot reload | `opts-bevy-bus-stops`, `opts-bevy-ground`, `opts-bevy-instancing`, `opts-bevy-moon-material`, `opts-bevy-season`, `opts-bevy-texture-sentinel`, `opts-cli`, `opts-core`, `opts-debounce`, `opts-gui`, `opts-logging`, `opts-position-tag`, `opts-sim`, `opts-traffic` | `opts-benchmark`, `opts-exhaust`, `opts-game` | Bevy Engine |
| **`opts-exhaust`** | L3 | Engine exhaust plumes of the player and the nearest vehicles: puff emission, the model outlet, the distance fade (split out of `opts-game`, M-0117 budget room; [plan](../../dev/crate-split-exhaust.md)) | `opts-bevy`, `opts-sim` | `opts-game` | Bevy Engine |
| **`opts-game`** | L3 | Game application: menus, world loading (tiles, traffic, pedestrians), state machine | `opts-bevy`, `opts-catalogue`, `opts-cli`, `opts-collision`, `opts-core`, `opts-exhaust`, `opts-gui`, `opts-hardware`, `opts-l10n`, `opts-logging`, `opts-map-advice`, `opts-scripted-drive`, `opts-sim`, `opts-steam`, `opts-stream-budget`, `opts-theme-files`, `opts-traffic` | `opts`, `opts-benchmark` | Bevy Engine |
| **`opts-bevy`** | L2 | Bevy loaders, materials, coordinates, vehicle/script/articulation bridges, control server, hot reload | `opts-cli`, `opts-core`, `opts-debounce`, `opts-gui`, `opts-logging`, `opts-position-tag`, `opts-sim`, `opts-traffic` | `opts-benchmark`, `opts-exhaust`, `opts-game`, `opts-game-state` | Bevy Engine |
| **`opts-game-state`** | L3 | Shared state types of the game: `AppState`, the alerts and viewpoint keys (split out of `opts-game`, OPTS-064 stage 2). Types and pure helpers only; file I/O and systems stay in `opts-game`. The ground index, the session registry, the settings, the look, the rail state and the in-game types are re-exported from `opts-ground-height`, `opts-session-vehicles`, `opts-game-settings`, `opts-rail-state` and `opts-in-game-types` (OPTS-084) | `opts-game-settings`, `opts-ground-height`, `opts-hud-keys`, `opts-in-game-types`, `opts-rail-state`, `opts-session-vehicles` | `opts-catalogue-service`, `opts-game`, `opts-settings-io`, `opts-shell-nav`, `opts-tile-loading`, `opts-world-load` | Bevy Engine |
| **`opts-ground-height`** | L3 | The ground index of the resident tiles: road samples, terrain and surface plates by cell, split out of `opts-game-state` (OPTS-084 stage 1). Bevy types through `opts-bevy`'s re-export of Bevy | `opts-bevy`, `opts-collision`, `opts-core`, `opts-model`, `opts-road-surf` | `opts-game-state` | Bevy Engine |
| **`opts-session-vehicles`** | L3 | The session registry types: ids, lifecycle, spawn requests, the vehicle record and its saved state, split out of `opts-game-state` (OPTS-084 stage 2). Bevy types through `opts-bevy`'s re-export of Bevy | `opts-bevy`, `opts-core`, `opts-sim`, `opts-world-stats` (external: `serde`, `serde_json`) | `opts-game-state` | Bevy Engine |
| **`opts-in-game-types`** | L3 | The in-game components, resources and load stages of the simulation session, split out of `opts-game-state` (OPTS-084 stage 5) | `opts-bevy` | `opts-game-state` | Bevy Engine |
| **`opts-rail-state`** | L3 | The rail-bound vehicle state: the vehicle part box (`BodyBox`), the composed units and the player's rail vehicle, split out of `opts-game-state` (OPTS-084 stage 4). Bevy types through `opts-bevy`'s re-export of Bevy | `opts-bevy`, `opts-sim` | `opts-game-state` | Bevy Engine |
| **`opts-game-settings`** | L3 | The persisted game settings (`GameSettings` with its defaults, session overlay and baseline) and the colour look (`Look`), split out of `opts-game-state` (OPTS-084 stage 3). File I/O stays in `opts-settings-io`. Bevy types through `opts-bevy`'s re-export of Bevy | `opts-bevy`, `opts-gui` (external: `serde`, `chrono`) | `opts-game-state` | Bevy Engine |
| **`opts-game`** | L3 | Game application: menus, world loading (tiles, traffic, pedestrians), state machine | `opts-bevy`, `opts-catalogue`, `opts-cli`, `opts-collision`, `opts-core`, `opts-exhaust`, `opts-game-state`, `opts-gui`, `opts-hardware`, `opts-l10n`, `opts-logging`, `opts-map-advice`, `opts-sim`, `opts-steam`, `opts-theme-files`, `opts-traffic` | `opts`, `opts-benchmark` | Bevy Engine |
| **`opts-gui`** | L2 | Material Design 3 UI widget library and theme tokens | `opts-l10n` | `opts-catalogue-service`, `opts-game`, `opts-game-settings`, `opts-notification`, `opts-shell-calendar`, `opts-shell-dialog`, `opts-shell-nav`, `opts-theme-files`, `opts-world-load` | Bevy UI |
| **`opts-road-surf`** | L2 | Fine road-texture unevenness: the `.surf` height maps, texture strips and the synthetic roughness per surface type (split out of `opts-game`'s `omsi_world`, OPTS-067 stage 1) | `opts-model` | `opts-ground-height`, `opts-world-load` | Pure Rust (external: `image`) |
| **`opts-bevy`** | L2 | Bevy loaders, materials, coordinates, vehicle/script/articulation bridges, control server, hot reload | `opts-cli`, `opts-core`, `opts-debounce`, `opts-gui`, `opts-logging`, `opts-position-tag`, `opts-sim`, `opts-traffic` | `opts-benchmark`, `opts-exhaust`, `opts-fleet-number`, `opts-game`, `opts-mesh-dir`, `opts-world-session` | Bevy Engine |
| **`opts-fleet-number`** | L3 | Vehicle fleet number drawn from the `.org` registration list of a `.bus` with the script seed (split out of `opts-game`'s `omsi_world`, OPTS-067 stage 1) | `opts-bevy`, `opts-core` | `opts-world-load` | Bevy Engine (via `opts-bevy`) |
| **`opts-mesh-dir`** | L3 | Base folder of a vehicle's mesh paths: the config folder or the model folder, by the meshes each resolves (split out of `opts-game`'s `omsi_world`, OPTS-067 stage 1) | `opts-bevy`, `opts-model` | `opts-world-load` | Bevy Engine (via `opts-bevy`) |
| **`opts-consist-plan`** | L2 | Where every file of a consist goes: the head's `[couple_back]` chain and the cars of a train formation, placed along the train's axis; `FormationCar` and `coupling_joint` moved here from `opts-world-load` (OPTS-093 step 1) | `opts-bevy`, `opts-core` | `opts-world-load` | Bevy Engine (`Vec3`, via `opts-bevy`), `tracing` |
| **`opts-tree-foliage`** | L2 | The foliage rule of scenery trees: which texture is a leaf texture, and which tree is modelled as a mesh (split out of `opts-world-load`, OPTS-093 step 2) | `opts-model` | `opts-world-load` | Pure Rust |
| **`opts-world-session`** | L3 | Resolved content paths and the menu's request for a world session (split out of `opts-game`'s `omsi_world`, OPTS-067 stage 1) | `opts-bevy` | `opts-world-load` | Bevy Engine (via `opts-bevy`) |
| **`opts-game`** | L3 | Game application: menus, world loading (tiles, traffic, pedestrians), state machine | `opts-bevy`, `opts-catalogue`, `opts-cli`, `opts-collision`, `opts-core`, `opts-exhaust`, `opts-fleet-number`, `opts-gui`, `opts-hardware`, `opts-l10n`, `opts-logging`, `opts-map-advice`, `opts-mesh-dir`, `opts-road-surf`, `opts-sim`, `opts-steam`, `opts-theme-files`, `opts-traffic`, `opts-traffic-schedule`, `opts-world-session` | `opts`, `opts-benchmark` | Bevy Engine |
| **`opts-bevy`** | L2 | Bevy loaders, materials, coordinates, vehicle/script/articulation bridges, control server, hot reload | `opts-audio`, `opts-bevy-bus-stops`, `opts-bevy-core`, `opts-bevy-ground`, `opts-bevy-instancing`, `opts-bevy-moon-material`, `opts-bevy-season`, `opts-bevy-texture-sentinel`, `opts-cli`, `opts-core`, `opts-debounce`, `opts-debugging`, `opts-importer`, `opts-light-quality`, `opts-light-quality-core`, `opts-logging`, `opts-main-camera`, `opts-model`, `opts-position-tag`, `opts-scene-trace`, `opts-sim`, `opts-spatial-zones`, `opts-terrain-core`, `opts-traffic`, `opts-traffic-schedule`, `opts-types` | `opts-ambient-occlusion`, `opts-anti-alias`, `opts-app-args`, `opts-attachments`, `opts-benchmark`, `opts-catalogue-service`, `opts-consist-plan`, `opts-exhaust`, `opts-fleet-number`, `opts-game`, `opts-game-settings`, `opts-ground-height`, `opts-hud-widgets`, `opts-in-game-types`, `opts-mesh-dir`, `opts-new-game-types`, `opts-notification`, `opts-pause-report`, `opts-rail-state`, `opts-repaints`, `opts-session-vehicles`, `opts-shell-calendar`, `opts-shell-dialog`, `opts-shell-nav`, `opts-vehicle-script-texture`, `opts-world-load`, `opts-world-session`, `opts-world-stats` | Bevy Engine |
| **`opts-shell-calendar`** | L3 | Date and time steppers, their arithmetic and the frame of a choice chip (split out of `opts-game`, OPTS-068 stage 1) | `opts-bevy`, `opts-gui` | `opts-game`, `opts-new-game-types` | Bevy UI |
| **`opts-shell-dialog`** | L3 | Confirmation dialogs: the spec, the card and the answer systems (split out of `opts-game`, OPTS-068 stage 1) | `opts-bevy`, `opts-gui` | `opts-game` | Bevy UI |
| **`opts-shell-nav`** | L3 | Shell navigation: the screen registry, the rail frame, the back stack, Esc and banners (split out of `opts-game`, OPTS-068 stage 2) | `opts-bevy`, `opts-game-state`, `opts-gui`, `opts-shell-icons`, `opts-shell-keys` | `opts-game`, `opts-notification` | Bevy UI |
| **`opts-notification`** | L3 | Notification service: toasts, errors with their durable place, and the refused-navigation toast (split out of `opts-game`'s `shell/notify`, OPTS-068 remainder) | `opts-bevy`, `opts-gui`, `opts-shell-keys`, `opts-shell-nav` (external: `bevy`, `tracing`) | `opts-game` | Bevy UI |
| **`opts-settings-io`** | L3 | Settings file I/O: `settings.toml`, `settings.db` and the background writer (split out of `opts-game`'s `settings`, OPTS-068 remainder) | `opts-game-state` (external: `directories`, `rusqlite`, `toml`, `tracing`) | `opts-catalogue-service`, `opts-game` | Pure Rust |
| **`opts-attachments`** | L3 | Spline attachments: placements of street furniture, fences and parking bays along splines, and the map-wide spline index (split out of `opts-game`, OPTS-067 stage 1) | `opts-bevy`, `opts-core`, `opts-importer` | `opts-game`, `opts-world-load` | Bevy Engine |
| **`opts-tile-loading`** | L3 | Tile loading controls (M-0080): the load-all and tile-radius decisions, the streaming budget and residency as pure functions (split out of `opts-game`, OPTS-067 stage 1) | `opts-game-state`, `opts-hardware`, `opts-stream-budget` | `opts-game`, `opts-world-load` | Pure Rust |
| **`opts-new-game-types`** | L3 | Plan-a-drive types without UI: the catalogue lists, the drive choices, the trip choice and the planner date arithmetic (split out of `opts-game`, OPTS-064 stage 3) | `opts-bevy`, `opts-shell-calendar` (external: `chrono`, `serde`) | `opts-catalogue-service`, `opts-game`, `opts-repaints`, `opts-world-load` | Bevy Engine |
| **`opts-repaints`** | L3 | Vehicle repaint discovery for the new-game vehicle tab: the `.bus`, `model.cfg` and `.cti` chain as pure file reads (split out of `opts-game`, OPTS-064 stage 3) | `opts-bevy`, `opts-core`, `opts-importer`, `opts-model`, `opts-new-game-types`, `opts-steam` | `opts-catalogue-service`, `opts-game`, `opts-world-load` | Pure Rust |
| **`opts-app-args`** | L3 | The parsed command line as a Bevy resource, `AppArgs` (split out of `opts-game`'s `app` module, OPTS-064 stage 3) | `opts-bevy`, `opts-cli` | `opts-catalogue-service`, `opts-game`, `opts-world-load` | Bevy Engine |
| **`opts-catalogue-service`** | L3 | Background discovery and menu lists backed by the SQLite catalogue: startup, the discovery thread and selection reconciliation (split out of `opts-game`, OPTS-064 stage 3) | `opts-app-args`, `opts-bevy`, `opts-catalogue`, `opts-game-state`, `opts-gui`, `opts-new-game-types`, `opts-repaints`, `opts-settings-io`, `opts-steam` | `opts-game`, `opts-world-load` | Bevy Engine |
| **`opts-traffic-schedule`** | L3 | Timetable logic for scheduled vehicles: which runs are on the road at a clock time and where a run is along its stops (split out of `opts-game`, OPTS-064 stage 3) | `opts-core` | `opts-bevy`, `opts-game`, `opts-world-load` | Pure Rust |
| **`opts-pause-report`** | L3 | Report dialog state helper for the pause menu (split out of `opts-game`, OPTS-068 stage 1) | `opts-bevy` | `opts-game` | Bevy Engine |
| **`opts-game`** | L3 | Game application: menus, world loading (tiles, traffic, pedestrians), state machine | `opts-bevy`, `opts-catalogue`, `opts-cli`, `opts-collision`, `opts-core`, `opts-exhaust`, `opts-gui`, `opts-hardware`, `opts-l10n`, `opts-logging`, `opts-map-advice`, `opts-pause-report`, `opts-shell-calendar`, `opts-shell-dialog`, `opts-shell-icons`, `opts-sim`, `opts-steam`, `opts-theme-files`, `opts-traffic` | `opts`, `opts-benchmark` | Bevy Engine |
| **`opts-hud-widgets`** | L3 | HUD widget vocabulary: slots, vehicle kinds, widget descriptors and the built-in registry (split out of `opts-game`, OPTS-062 stage 1; [issue](../../planning/issues/tasks/OPTS-062-split-opts-game.md)) | `opts-bevy` (external: `serde`) | `opts-game` | Bevy Engine |
| **`opts-game`** | L3 | Game application: menus, world loading (tiles, traffic, pedestrians), state machine | `opts-ambient-occlusion`, `opts-anti-alias`, `opts-app-args`, `opts-attachments`, `opts-bevy`, `opts-catalogue`, `opts-catalogue-service`, `opts-cli`, `opts-collision`, `opts-core`, `opts-debugging`, `opts-exhaust`, `opts-game-state`, `opts-gui`, `opts-hardware`, `opts-hud-keys`, `opts-hud-widgets`, `opts-l10n`, `opts-load-problem`, `opts-logging`, `opts-map-advice`, `opts-minimap-zoom-canvas`, `opts-model`, `opts-new-game-types`, `opts-notification`, `opts-passenger-spec`, `opts-pause-report`, `opts-repaints`, `opts-save-error`, `opts-settings-io`, `opts-shell-calendar`, `opts-shell-dialog`, `opts-shell-icons`, `opts-shell-keys`, `opts-shell-nav`, `opts-sim`, `opts-steam`, `opts-stream-budget`, `opts-theme-files`, `opts-tile-loading`, `opts-traffic`, `opts-traffic-schedule`, `opts-vehicle-gears`, `opts-world-load` | `opts`, `opts-benchmark` | Bevy Engine |
| **`opts`** | L3 | Workspace root binary | `opts-game` | *None (executable root)* | — |
| **`opts-tools`** | L3 | File inspection tool (`inspect`) | `opts-core`, `opts-hardware`, `opts-l10n` | *None (executable root)* | CLI Tooling |
| **`opts-benchmark`** | L3 | Scenery object load verification harness ([spec](scenery-benchmark.md)): an off-screen worker that rebuilds objects through the loader and a supervisor | `opts-bevy`, `opts-bevy-ground`, `opts-catalogue`, `opts-core`, `opts-game`, `opts-importer`, `opts-model`, `opts-sim`, `opts-traffic` | *None (executable root)* | Bevy |
| **`opts-debugger`** | L3 | Development toolkit (OPTS-096): run-analysis tools for frames, timing, bundles and scene traces; skeleton, no tool yet. Not part of the game: no game crate depends on it | *None* (external: `clap`, `thiserror`) | *None (executable root)* | CLI Tooling |
| **`opts-anti-alias`** | L3 | Main camera anti-aliasing mode (`graphics.aa`: off, MSAA 4x, SMAA; M-0122) | `opts-bevy` | `opts-ambient-occlusion`, `opts-game` | Bevy Engine |
| **`opts-ambient-occlusion`** | L3 | Main camera ambient occlusion mode (`graphics.ao`: off, on; granted only without MSAA; M-0122) | `opts-anti-alias`, `opts-bevy` | `opts-game` | Bevy Engine |

*Table regenerated from `cargo metadata` (normal dependencies) on 2026-10-11 by the [critical review](../meta/critical-review-2026-10-11.md) (F-011). Two edges break the intended layering: `opts-bevy` → `opts-gui` (reporting modal) and `opts-bevy` → `opts-cli` (audit 5037f89a A-F-015, M-0046). The Mermaid diagram above has not been updated yet (M-0041).*
---

## 🔒 Invariant Boundary Rules

1. **`opts-omsi` Zero-Engine & Zero-IO Invariant, and the legacy/native boundary ([ADR-0014](../adr/0014-data-model-separation.md)):**
   - Must never depend on `bevy`, `wgpu`, or windowing crates, and never on `opts-model`.
   - Must never perform synchronous file I/O (`std::fs::File`, `std::io::Read`). All parsers operate strictly on in-memory slices (`&str`, `&[u8]`).
   - It is a **leaf adapter**: `opts-bevy`, `opts-sim`, `opts-traffic`, `opts-car-following`, `opts-gui` and `opts-catalogue` must not depend on it (directly or through the `opts-core` facade) in new code. The uses that remain are counted by `scripts/omsi_uses.py` against `docs/dev/omsi-uses-known.txt`; the count may only fall. `opts-game` is the composition root and may wire the OMSI source through `opts-importer`.
   - `opts-model` and `opts-omsi` share only `opts-types` and never import each other; `opts-importer` is the only crate that depends on both.
2. **`opts-sim` Zero-Engine & Zero-IO Invariant:**
   - Must never depend on `bevy` or rendering crates.
   - Simulation logic must remain 100% deterministic and headless-runnable.
3. **`opts-logging` Zero-OPTS Invariant:**
   - Must never depend on any OPTS internal crate (`opts-omsi`, `opts-sim`, etc.).
   - Provides pure tracing layers, rotation policies, and file writers.
4. **Engine Access Gating:**
   - Only `opts-bevy`, `opts-gui`, and `opts-game` are permitted to declare `bevy` as a dependency. The list does not grow; it shrinks over time (owner decision, OPTS-127).
   - **Amendment (OPTS-127, owner's choice of option (a), 2026-11-30):** the lower facade `opts-bevy-core` also declares `bevy`. It holds the Bevy re-export that the leaf crates import through, and `opts-bevy` re-exports it. It is the only addition to this list; no other crate may be added.
   - **Amendment (OPTS-064 stage 2, owner-approved):** the exempt crates are also the Bevy-facing type crates listed in the inventory with the coupling "Bevy Engine": currently `opts-game-state`. They may declare `bevy` for the derives of their types, and they hold types and pure helpers only; systems, plugins, UI and file I/O stay in `opts-game`.
