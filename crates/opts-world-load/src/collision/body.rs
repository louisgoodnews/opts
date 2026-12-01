//! The boxes of vehicles: the head unit's `.bus` box, the body of one part and the measured box
//! of an AI vehicle.

use opts_bevy::bevy::ecs::component::{Component, ComponentCloneBehavior, Mutable, StorageType};
use opts_bevy::bevy::prelude::*;

pub use opts_game_state::in_game::omsi_world::body::BodyBox;

/// The box of the player's head unit (`[boundingbox]` of its `.bus`).
#[derive(Debug, Clone, Copy)]
pub struct PlayerBox(pub BodyBox);

impl Component for PlayerBox {
    const STORAGE_TYPE: StorageType = StorageType::Table;
    type Mutability = Mutable;

    fn clone_behavior() -> ComponentCloneBehavior {
        ComponentCloneBehavior::clone::<Self>()
    }
}

/// The measured box of an AI vehicle, in its own frame: centre and half extents of its meshes
/// `(right, up, back)` as Bevy sees them.
#[derive(Debug, Clone, Copy)]
pub struct VehicleCollider {
    pub(super) centre: Vec3,
    pub(super) half: Vec3,
}

impl Component for VehicleCollider {
    const STORAGE_TYPE: StorageType = StorageType::Table;
    type Mutability = Mutable;

    fn clone_behavior() -> ComponentCloneBehavior {
        ComponentCloneBehavior::clone::<Self>()
    }
}
