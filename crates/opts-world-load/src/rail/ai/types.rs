//! The AI pools, the AI train and the spawn inputs: the records the AI traffic keeps.

use super::*;
use opts_bevy::bevy::ecs::component::{
    Component, ComponentCloneBehavior, ComponentId, Mutable, RequiredComponentsRegistrator,
    StorageType,
};
use opts_bevy::bevy::ecs::resource::Resource;
use opts_bevy::resource_marker;

/// Rail vehicles found in the map's AI lists.
#[derive(Default)]
pub struct RailAiPool {
    pub(in super::super) started: bool,
    pub(in super::super) specs: Vec<TrainSpec>,
    pub(in super::super) elapsed: f32,
    pub(in super::super) rng: u32,
    /// The vehicle files of every list group and depot group, by lower-case group name (the
    /// `vehicle_group` of a timetable tour).
    pub(in super::super) group_vehicles: std::collections::HashMap<String, Vec<String>>,
    /// The vehicle files (lower case) that are rail vehicles.
    pub(in super::super) rail_files: std::collections::HashSet<String>,
    /// The track elements each spec may use, aligned with `specs`; `None` is no restriction
    /// (OPTS-153, see [`super::tracks`]).
    pub(in super::super) track_ids: Vec<Option<std::sync::Arc<std::collections::HashSet<u64>>>>,
}

impl Component for RailAiPool {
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

impl Resource for RailAiPool {}

/// Riders found in the map's AI lists (light `[type] 2` vehicles: bicycles, e-scooters).
#[derive(Default)]
pub struct BikeAiPool(pub(super) RailAiPool);

impl Component for BikeAiPool {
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

impl Resource for BikeAiPool {}

/// A running AI train.
pub struct AiTrain {
    pub(in super::super) bike: bool,
    pub(in super::super) train: Train,
    pub(in super::super) speed: f32,
    pub(in super::super) composition: VehicleComposition,
    /// Half bogie span of the head unit.
    pub(in super::super) wheel_angle: f32,
    /// The timetable run it drives, if it is a scheduled train.
    pub(in super::super) plan: Option<super::scheduled::RailPlan>,
}

impl Component for AiTrain {
    const STORAGE_TYPE: StorageType = StorageType::Table;
    type Mutability = Mutable;

    fn clone_behavior() -> ComponentCloneBehavior {
        ComponentCloneBehavior::Default
    }
}

/// The settings, networks and spec pools of AI trains and cyclists.
pub type AiFleet<'w> = (
    Res<'w, RailSettings>,
    Res<'w, BikeSettings>,
    Res<'w, RailNetwork>,
    Res<'w, BikeNetwork>,
    ResMut<'w, RailAiPool>,
    ResMut<'w, BikeAiPool>,
);

/// The asset stores the AI vehicles' meshes are added to.
pub type AiAssets<'w> = (
    ResMut<'w, Assets<Mesh>>,
    ResMut<'w, Assets<StandardMaterial>>,
    ResMut<'w, Assets<Image>>,
    Option<ResMut<'w, Assets<opts_bevy::glass::ext::GlassMaterial>>>,
);

/// The canvases of a unit's script textures.
pub(in super::super) type ScriptCanvases =
    std::sync::Arc<std::sync::RwLock<Vec<opts_core::formats::script_texture::CpuScriptTexture>>>;

pub(in super::super) type SpawnAssets<'a> = crate::stores::SegmentStores<'a>;
