//! The Bevy trait impls of the wizard's types (OPTS-127 stage 2): written by hand, not derived, so
//! the crate needs no direct `bevy` declaration. Resources use sparse-set storage and register
//! `IsResource`, as `#[derive(Resource)]` does.

use super::{GameCatalogue, NewGameScreenRoot, NewGameSetup};

impl opts_bevy::bevy::ecs::component::Component for NewGameScreenRoot {
    const STORAGE_TYPE: opts_bevy::bevy::ecs::component::StorageType =
        opts_bevy::bevy::ecs::component::StorageType::Table;
    type Mutability = opts_bevy::bevy::ecs::component::Mutable;

    fn clone_behavior() -> opts_bevy::bevy::ecs::component::ComponentCloneBehavior {
        opts_bevy::bevy::ecs::component::ComponentCloneBehavior::Default
    }
}

impl opts_bevy::bevy::ecs::component::Component for GameCatalogue {
    const STORAGE_TYPE: opts_bevy::bevy::ecs::component::StorageType =
        opts_bevy::bevy::ecs::component::StorageType::SparseSet;
    type Mutability = opts_bevy::bevy::ecs::component::Mutable;

    fn register_required_components(
        _component_id: opts_bevy::bevy::ecs::component::ComponentId,
        required_components: &mut opts_bevy::bevy::ecs::component::RequiredComponentsRegistrator,
    ) {
        opts_bevy::resource_marker::register_resource_marker::<Self>(required_components);
    }

    fn clone_behavior() -> opts_bevy::bevy::ecs::component::ComponentCloneBehavior {
        opts_bevy::bevy::ecs::component::ComponentCloneBehavior::clone::<Self>()
    }
}

impl opts_bevy::bevy::ecs::resource::Resource for GameCatalogue {}

impl opts_bevy::bevy::ecs::component::Component for NewGameSetup {
    const STORAGE_TYPE: opts_bevy::bevy::ecs::component::StorageType =
        opts_bevy::bevy::ecs::component::StorageType::SparseSet;
    type Mutability = opts_bevy::bevy::ecs::component::Mutable;

    fn register_required_components(
        _component_id: opts_bevy::bevy::ecs::component::ComponentId,
        required_components: &mut opts_bevy::bevy::ecs::component::RequiredComponentsRegistrator,
    ) {
        opts_bevy::resource_marker::register_resource_marker::<Self>(required_components);
    }

    fn clone_behavior() -> opts_bevy::bevy::ecs::component::ComponentCloneBehavior {
        opts_bevy::bevy::ecs::component::ComponentCloneBehavior::clone::<Self>()
    }
}

impl opts_bevy::bevy::ecs::resource::Resource for NewGameSetup {}
