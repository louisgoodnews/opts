//! OPTS-126: a resource is registered as a resource, not as a plain component. Bevy 0.20 stores a
//! resource as an entity with an `IsResource` marker, and the resource component uses sparse-set
//! storage. The derive wrote both; the manual impls must write both too.

use opts_bevy::bevy::app::App;
use opts_bevy::bevy::ecs::component::StorageType;
use opts_bevy::bevy::ecs::resource::IsResource;

/// Inserts `value` and checks the resource is registered as the derive registered it.
fn assert_registered_as_resource<T: opts_bevy::bevy::ecs::resource::Resource>(value: T) {
    let mut app = App::new();
    app.insert_resource(value);
    let world = app.world_mut();
    assert!(
        world.contains_resource::<T>(),
        "{} is not registered as a resource",
        std::any::type_name::<T>()
    );
    let id = world
        .components()
        .component_id::<T>()
        .expect("the resource component is registered");
    let storage = world
        .components()
        .get_info(id)
        .expect("the resource component has info")
        .storage_type();
    assert_eq!(
        storage,
        StorageType::SparseSet,
        "{} must use sparse-set storage, as #[derive(Resource)] did",
        std::any::type_name::<T>()
    );
    let markers = world
        .query::<&IsResource>()
        .iter(world)
        .filter(|marker| marker.resource_component_id() == id)
        .count();
    assert_eq!(markers, 1, "one IsResource marker entity for this resource");
}

#[test]
fn simulation_load_state_is_a_resource() {
    assert_registered_as_resource(opts_in_game_types::SimulationLoadState::default());
}

#[test]
fn in_game_session_info_is_a_resource() {
    assert_registered_as_resource(opts_in_game_types::InGameSessionInfo::default());
}
