//! Settings of the AI road traffic (the baseline density).

use super::DEFAULT_TRAFFIC_BASELINE;
use opts_bevy::bevy::ecs::component::{
    Component, ComponentCloneBehavior, ComponentId, Mutable, RequiredComponentsRegistrator,
    StorageType,
};
use opts_bevy::bevy::ecs::resource::Resource;
use opts_bevy::resource_marker;

/// Traffic settings.
#[derive(Clone, Copy)]
pub struct TrafficSettings {
    /// Baseline of driving AI vehicles around the player (`0` disables traffic).
    pub baseline: usize,
}

impl Component for TrafficSettings {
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

impl Resource for TrafficSettings {}

impl Default for TrafficSettings {
    fn default() -> Self {
        Self {
            baseline: DEFAULT_TRAFFIC_BASELINE,
        }
    }
}
