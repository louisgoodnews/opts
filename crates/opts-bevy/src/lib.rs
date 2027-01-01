//! # OPTS Bevy (`opts-bevy`)
//!
//! Bevy engine integration, coordinate conversion bridges, and asset loaders
//! for Open Public Transport Simulator (OPTS).
//!
//! This crate bridges pure OMSI data structures parsed by `opts-core` into native
//! Bevy ECS components and rendering resources (`Mesh`, `Material`, `AssetLoader`).
//!
//! ## Coordinate Conversions
//!
//! - **OMSI Meshes (`.o3d`, `.x`)**: Left-handed Y-up (+X right, +Y up, +Z forward).
//! - **OMSI Entities & Vehicles (`.bus`, `.map`)**: Right-handed Z-up (+X right, +Y forward, +Z up).
//! - **Bevy Engine Space**: Right-handed Y-up (+X right, +Y up, -Z forward, +Z back).
//!
//! See [`coordinates.md`](../../../docs/src/architecture/coordinates.md) for full details.

#![deny(unsafe_code)]

// The Bevy engine, re-exported so that the crates split out of `opts-game-state` (OPTS-084)
// import Bevy through this crate and not on their own. The lower facade `opts-bevy-core`
// (OPTS-127) holds the re-export; the leaf crates below `opts-bevy` import it from there.
pub use opts_bevy_core::bevy;
// The `IsResource` marker of hand-written resource impls (OPTS-127 stage 2): the crates above
// `opts-bevy` in the graph use it through this path.
// Stage 3 uses the same helper for its resource impls.
pub use opts_bevy_core::resource_marker;

pub mod action_keys;
pub mod ai_variables;
pub mod articulation;
pub use opts_audio as audio;
pub mod bloom;
pub use opts_bevy_bus_stops as bus_stops;
pub mod cab_switch;
pub mod camera;
pub mod capture;
pub mod consist_scripts;
pub mod control;
pub mod coords;
pub mod door_camera;
pub mod environment;
pub mod free_texture;
pub mod gamepad_input;
pub mod glass;
pub use opts_bevy_ground as ground;
pub mod ground_material;
pub mod head_track;
pub mod host_callbacks;
pub mod hot_reload;
pub mod human;
pub mod install;
pub use opts_bevy_instancing as instancing;
pub mod light_cones;
pub use opts_light_quality as light_quality;
pub mod light_rooms;
pub mod loader;
pub mod map_stream;
pub mod material;
pub mod mesh;
pub mod mirrors;
pub mod model;
pub mod moon;
pub use opts_bevy_moon_material as moon_material;
pub mod mouse_driving;
pub mod overlays;
pub mod plugin;
pub use opts_position_tag as position_tag;
pub mod rail_controls;
pub mod reflections;
pub use opts_bevy_instancing::render_stats;
pub mod reporting;
pub mod route;
pub use opts_scene_trace as scene_trace;
pub mod scenery;
pub mod scenery_runtime;
pub mod script_text;
pub use opts_bevy_season as season;
pub mod sky_cube;
pub use opts_spatial_zones as spatial_zones;
pub mod sun_rays;
pub mod terrain;
pub mod terrain_query;
pub mod testing;
pub mod text_texture;
pub mod texture;
pub mod texture_filter;
pub use opts_bevy_texture_sentinel as texture_sentinel;
pub mod toast_request;
pub mod tree_wind;
pub mod vehicle;
pub mod vehicle_anim;
pub mod vehicle_glow;
pub mod vehicle_lights;
pub mod vehicle_remote;
pub mod vehicle_script;
pub mod vehicle_setup;
pub mod vehicle_sim;
pub mod vehicle_triggers;
pub mod view_scope;
pub mod water;
pub mod weather;

mod reexports;

pub use reexports::*;

/// System set of the rail-bound player's track step: runs after the road physics and before the
/// articulation of the following units.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, bevy::ecs::schedule::SystemSet)]
pub struct RailSet;
