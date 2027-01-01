//! Bus stops of the map (M-0101): the objects whose `.sco` says `[busstop]`. The depot places
//! (M-0158, [`depot`]) are read the same way, from the objects whose `.sco` says `[depot]`.
//!
//! The marker's position and heading are where a bus stops: the heading is the direction of the
//! road, the kerb is on its right. Waiting passengers stand beside it ([`BusStopMarker::waiting_area`]).

use opts_bevy_core::bevy::prelude::*;

pub mod depot;

/// A bus stop placed in a tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BusStopMarker {
    /// The object's ID code in the map.
    pub id_code: u64,
}

/// How far from the marker's line the passengers wait (m, to the right).
pub const WAITING_SIDE_M: f32 = 2.2;
/// Half the length of the waiting area along the road (m).
pub const WAITING_HALF_LENGTH_M: f32 = 3.0;

impl BusStopMarker {
    /// A waiting place in world space for slot `slot` of the stop at `transform`: spread along the
    /// road beside the marker, on the kerb side (the marker's local +X, right of the heading).
    #[must_use]
    pub fn waiting_area(transform: &Transform, slot: u32) -> Vec3 {
        // Bevy: the object's forward is -Z, right is +X.
        let along = (((slot * 7 + 3) % 13) as f32 / 12.0 - 0.5) * 2.0 * WAITING_HALF_LENGTH_M;
        let side = WAITING_SIDE_M + ((slot * 5) % 4) as f32 * 0.35;
        transform.translation + transform.rotation * Vec3::new(side, 0.0, -along)
    }
}

/// The nearest stop within `max_m` of `at` (world space, horizontal distance).
#[must_use]
pub fn nearest_stop<'a>(
    stops: impl IntoIterator<Item = (Entity, &'a Transform)>,
    at: Vec3,
    max_m: f32,
) -> Option<(Entity, f32)> {
    stops
        .into_iter()
        .map(|(e, t)| {
            let d = Vec2::new(t.translation.x - at.x, t.translation.z - at.z).length();
            (e, d)
        })
        .filter(|(_, d)| *d <= max_m)
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

impl opts_bevy_core::bevy::ecs::component::Component for BusStopMarker {
    const STORAGE_TYPE: opts_bevy_core::bevy::ecs::component::StorageType =
        opts_bevy_core::bevy::ecs::component::StorageType::Table;
    type Mutability = opts_bevy_core::bevy::ecs::component::Mutable;

    fn clone_behavior() -> opts_bevy_core::bevy::ecs::component::ComponentCloneBehavior {
        opts_bevy_core::bevy::ecs::component::ComponentCloneBehavior::clone::<Self>()
    }
}

#[cfg(test)]
#[path = "tests/unit.rs"]
mod tests;
