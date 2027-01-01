//! Bevy trait impls of the streaming types (OPTS-127 stage 3, hand-written in place of the derive), and
//! the `SystemParam` tuple of [`StreamViewpoint`] with its conversion.

use super::*;
use opts_bevy::bevy::ecs::component::{Component, ComponentCloneBehavior, Mutable, StorageType};

impl Component for TileRoot {
    const STORAGE_TYPE: StorageType = StorageType::Table;
    type Mutability = Mutable;

    fn clone_behavior() -> ComponentCloneBehavior {
        ComponentCloneBehavior::clone::<Self>()
    }
}

/// The `SystemParam` tuple of [`StreamViewpoint`]: the system takes this and builds the struct from it.
pub type StreamViewpointParams<'w, 's> = (
    Query<'w, 's, &'static GlobalTransform, With<opts_bevy::MainCamera>>,
    Query<'w, 's, &'static GlobalTransform, With<opts_bevy::PlayerVehicle>>,
    Res<'w, Time>,
);

impl<'w, 's> From<StreamViewpointParams<'w, 's>> for StreamViewpoint<'w, 's> {
    fn from((camera, vehicle, time): StreamViewpointParams<'w, 's>) -> Self {
        Self {
            camera,
            vehicle,
            time,
        }
    }
}
