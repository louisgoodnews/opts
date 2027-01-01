//! Depot places of the map (M-0158): the placed objects whose `.sco` says `[depot]`, read the way
//! a bus stop is read. The marker's position is the place; the depot model takes the ground
//! positions ([`ground_positions`]) and checks whether a bus stands at one
//! (`opts_sim::vehicle::depot::DepotContext::at_places`).

use opts_bevy_core::bevy::prelude::*;

/// A depot place placed in a tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepotPlaceMarker {
    /// The object's ID code in the map.
    pub id_code: u64,
}

/// The ground positions (x and z, metres) of the given depot place transforms, in order.
#[must_use]
pub fn ground_positions<'a>(places: impl IntoIterator<Item = &'a Transform>) -> Vec<Vec2> {
    places
        .into_iter()
        .map(|t| Vec2::new(t.translation.x, t.translation.z))
        .collect()
}

impl opts_bevy_core::bevy::ecs::component::Component for DepotPlaceMarker {
    const STORAGE_TYPE: opts_bevy_core::bevy::ecs::component::StorageType =
        opts_bevy_core::bevy::ecs::component::StorageType::Table;
    type Mutability = opts_bevy_core::bevy::ecs::component::Mutable;

    fn clone_behavior() -> opts_bevy_core::bevy::ecs::component::ComponentCloneBehavior {
        opts_bevy_core::bevy::ecs::component::ComponentCloneBehavior::clone::<Self>()
    }
}

#[cfg(test)]
#[path = "depot/tests/unit.rs"]
mod tests;
