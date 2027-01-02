//! The cabin filter (OPTS-296, decision 0099): how much of an **outside** sound is heard from
//! inside the player's cabin.
//!
//! Outside are the sounds of other vehicles (AI doors and horn) and the scenery one-shots that are
//! not interior sounds (`[viewpoint]` 2 and 6). The player's own vehicle is never filtered. The
//! listener is inside in the cockpit and passenger views, never in the external view, and in the
//! walking and free views when it is in the body box of the player's vehicle. The filter is an
//! attenuation only and **neutral** (1.0) until the OMSI audio experiment gives a value (audio
//! system page, section 11).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use opts_bevy::{AiVariables, CameraMode, CameraState, MainCamera, PlayerVehicle};

use crate::player_sound::{listener_in_cabin, Rooms};

/// The level of an outside sound heard from inside the cabin.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct CabinFilter {
    /// Linear factor on the source's level, `0..=1`; 1 leaves the sound as it is.
    pub gain: f32,
}

impl Default for CabinFilter {
    fn default() -> Self {
        Self { gain: 1.0 }
    }
}

/// The camera mode to judge **another** vehicle's inside by: the cockpit and passenger views are in
/// the player's own cabin, so they are outside every other vehicle.
#[must_use]
pub fn foreign_view(mode: Option<CameraMode>) -> Option<CameraMode> {
    match mode {
        Some(CameraMode::Cockpit | CameraMode::Passenger) => Some(CameraMode::External),
        other => other,
    }
}

/// What the sound systems need to know about the player's cabin.
#[derive(SystemParam)]
pub struct Cabin<'w, 's> {
    camera: Option<Res<'w, CameraState>>,
    listener: Query<'w, 's, &'static GlobalTransform, With<MainCamera>>,
    own: Query<'w, 's, (Entity, &'static GlobalTransform), With<PlayerVehicle>>,
    ai: Query<'w, 's, (), With<AiVariables>>,
    rooms: Option<Res<'w, Rooms>>,
    filter: Option<Res<'w, CabinFilter>>,
}

impl Cabin<'_, '_> {
    /// Whether `vehicle` (the head) is another vehicle than the player's: one the traffic drives.
    #[must_use]
    pub fn is_foreign(&self, vehicle: Entity) -> bool {
        self.ai.contains(vehicle)
    }

    /// The camera mode by which the inside of `vehicle` is judged.
    #[must_use]
    pub fn view_of(&self, vehicle: Entity) -> Option<CameraMode> {
        let mode = self.camera.as_ref().map(|c| c.mode);
        if self.is_foreign(vehicle) {
            foreign_view(mode)
        } else {
            mode
        }
    }

    /// The factor on the level of a sound of `vehicle`: filtered when it is another vehicle's.
    #[must_use]
    pub fn level_for(&self, vehicle: Entity) -> f32 {
        if self.is_foreign(vehicle) {
            self.outside_level()
        } else {
            1.0
        }
    }

    /// The factor on the level of an outside sound: the filter's gain while the listener is in the
    /// player's cabin, else 1.
    #[must_use]
    pub fn outside_level(&self) -> f32 {
        let mode = self.camera.as_ref().map(|c| c.mode);
        let inside = match mode {
            Some(CameraMode::Cockpit | CameraMode::Passenger) => true,
            Some(CameraMode::External) => false,
            _ => self.listener.iter().next().is_some_and(|ear| {
                self.own.iter().any(|(vehicle, tf)| {
                    self.rooms
                        .as_ref()
                        .and_then(|r| r.inside(vehicle))
                        .unwrap_or_else(|| listener_in_cabin(mode, tf, ear.translation()))
                })
            }),
        };
        match (&self.filter, inside) {
            (Some(filter), true) => filter.gain.clamp(0.0, 1.0),
            _ => 1.0,
        }
    }
}
