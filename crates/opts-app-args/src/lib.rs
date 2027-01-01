//! The parsed command line as a Bevy resource (split out of `opts-game`'s `app` module, OPTS-064
//! stage 3). `opts-game` re-exports it as `opts_game::AppArgs`, so consumer paths do not change.

use opts_cli::CliArgs;

/// Resource storing the parsed CLI arguments.
#[derive(Debug, Clone)]
pub struct AppArgs(pub CliArgs);

impl opts_bevy::bevy::ecs::component::Component for AppArgs {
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

impl opts_bevy::bevy::ecs::resource::Resource for AppArgs {}
