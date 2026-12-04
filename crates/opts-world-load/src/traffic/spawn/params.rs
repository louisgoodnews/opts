//! The system parameters of [`spawn_traffic`](super::spawn_traffic), bundled to keep its signature short.

use opts_bevy::bevy::prelude::*;

use super::*;

/// The timers of the spawner, kept between runs.
pub type SpawnLocals<'s> = (Local<'s, f32>, Local<'s, f32>, Local<'s, [u32; 5]>);

/// The traffic state, settings and session facts the spawner reads and writes.
pub type SpawnContext<'w> = (
    ResMut<'w, TrafficState>,
    ResMut<'w, TrafficPool>,
    Res<'w, TrafficSettings>,
    ResMut<'w, ScheduledTraffic>,
    Option<Res<'w, opts_bevy::SessionEnvironment>>,
    Option<Res<'w, crate::ChronoState>>,
);

/// The asset stores the spawned vehicles' meshes are added to.
pub type SpawnStores<'w> = (
    ResMut<'w, Assets<Mesh>>,
    ResMut<'w, Assets<StandardMaterial>>,
    ResMut<'w, Assets<Image>>,
    Option<ResMut<'w, Assets<opts_bevy::glass::ext::GlassMaterial>>>,
);
