//! Pedestrians walking on the footpaths of the loaded tiles.
//!
//! Lanes come from the type-1 `[path]` records of spline profiles and scenery objects
//! ([`opts_sim::pedestrian`]); characters are the `.hum` files of the map's `humans.txt`, built
//! with the same rig as the player ([`opts_bevy::spawn_human`]). See
//! `docs/src/simulation/pedestrians.md`.

use opts_bevy::bevy::mesh::skinning::SkinnedMeshInverseBindposes;
use opts_bevy::bevy::prelude::*;
use opts_bevy::coords::{omsi_euler_to_bevy_quat, omsi_to_bevy_pos};
use opts_bevy::TileTerrain;
use opts_bevy::{pose_rotations, rest_pivots, spawn_human, Human, HumanPose, ModelPart};
use opts_model::HumanProfileRecord;
use opts_model::MapObjectRecord;
use opts_sim::pedestrian::{
    gait, lanes_from_object, lanes_from_spline, Advance, FootLane, PedestrianNet, Walker,
};

use opts_game_state::in_game::types::InGameEntity;
use opts_holidays::Holidays;
use opts_traffic::SignalKey;

use super::vehicle::load_human_parts;
use super::WorldLoadJob;
use opts_bevy::bevy::ecs::component::{
    Component, ComponentCloneBehavior, ComponentId, Mutable, RequiredComponentsRegistrator,
    StorageType,
};
use opts_bevy::bevy::ecs::resource::Resource;
use opts_bevy::resource_marker;

/// Default baseline of pedestrians around the player (setting `gameplay.pedestrians`): how many
/// there are when the map's passenger factor (`[trafficdensity_passenger]`) is 1. The footpaths
/// hold at most one per `MIN_PATH_SPACING_M`.
pub const DEFAULT_PEDESTRIAN_BASELINE: usize = 120;
/// Closest spacing (m of footpath in the loaded tiles) the paths are filled to.
pub(super) const MIN_PATH_SPACING_M: f32 = 8.0;
/// Pedestrians appear at least this far from the camera (m)…
pub(super) const SPAWN_MIN_M: f32 = 25.0;
/// …and at most this far.
pub(super) const SPAWN_MAX_M: f32 = 140.0;
/// Pedestrians farther than this are removed (m).
pub(super) const DESPAWN_M: f32 = 175.0;
/// Seconds between spawn attempts.
pub(super) const SPAWN_INTERVAL_S: f32 = 0.3;

/// The footpath network of the resident tiles.
#[derive(Default)]
pub struct PedestrianNetwork(pub PedestrianNet);

impl Component for PedestrianNetwork {
    const STORAGE_TYPE: StorageType = StorageType::SparseSet;
    type Mutability = Mutable;

    fn register_required_components(
        _component_id: ComponentId,
        required_components: &mut RequiredComponentsRegistrator,
    ) {
        resource_marker::register_resource_marker::<Self>(required_components);
    }

    fn clone_behavior() -> ComponentCloneBehavior {
        ComponentCloneBehavior::Default
    }
}

impl Resource for PedestrianNetwork {}

/// Pedestrian settings.
#[derive(Clone, Copy)]
pub struct PedestrianSettings {
    /// Baseline of living pedestrians (`0` disables them).
    pub baseline: usize,
}

impl Component for PedestrianSettings {
    const STORAGE_TYPE: StorageType = StorageType::SparseSet;
    type Mutability = Mutable;

    fn register_required_components(
        _component_id: ComponentId,
        required_components: &mut RequiredComponentsRegistrator,
    ) {
        resource_marker::register_resource_marker::<Self>(required_components);
    }

    fn clone_behavior() -> ComponentCloneBehavior {
        ComponentCloneBehavior::clone::<Self>()
    }
}

impl Resource for PedestrianSettings {}

impl Default for PedestrianSettings {
    fn default() -> Self {
        Self {
            baseline: DEFAULT_PEDESTRIAN_BASELINE,
        }
    }
}

/// A loaded character model.
pub(super) struct Variant {
    pub(super) name: String,
    pub(super) profile: HumanProfileRecord,
    pub(super) parts: Vec<ModelPart>,
}

/// Character models of the map's `humans.txt`, loaded on demand.
#[derive(Default)]
pub struct PedestrianPool {
    /// Entries of `humans.txt` (duplicates weight the draw).
    pub(super) entries: Vec<String>,
    /// Distinct entries and their loaded model, load attempts so far.
    pub(super) slots: Vec<(String, Option<Variant>, u32)>,
    pub(super) started: bool,
    /// The passenger system needs the characters even when the walkers are off.
    pub(super) wanted: bool,
    pub(super) rng: u32,
    pub(super) frames: u32,
    /// The map's holidays (`Holidays.txt`); the default when the file is missing.
    pub(super) holidays: Holidays,
}

impl Component for PedestrianPool {
    const STORAGE_TYPE: StorageType = StorageType::SparseSet;
    type Mutability = Mutable;

    fn register_required_components(
        _component_id: ComponentId,
        required_components: &mut RequiredComponentsRegistrator,
    ) {
        resource_marker::register_resource_marker::<Self>(required_components);
    }

    fn clone_behavior() -> ComponentCloneBehavior {
        ComponentCloneBehavior::Default
    }
}

impl Resource for PedestrianPool {}

/// Component of a living pedestrian.
pub struct Pedestrian {
    pub(super) walker: Walker,
    pub(super) leg_m: f32,
}

impl Component for Pedestrian {
    const STORAGE_TYPE: StorageType = StorageType::Table;
    type Mutability = Mutable;

    fn clone_behavior() -> ComponentCloneBehavior {
        ComponentCloneBehavior::Default
    }
}

mod crossings;
pub use crossings::{set_crossing_aspects, PedestrianCrossings};
mod lanes;
pub(super) use lanes::{register_tile, tile_lanes, unregister_tile};
mod load;
pub use load::load_variants;

mod systems;
pub use systems::passenger_factor;
pub use systems::pedestrian_density_for_date;
pub use systems::{configure_pedestrians, move_pedestrians, spawn_pedestrians};

mod actor;
pub use actor::{advance_phase, apply_gait, apply_rest_pose, apply_seated_pose};

#[cfg(test)]
#[path = "pedestrians/tests/unit.rs"]
mod tests;
