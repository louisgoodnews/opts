//! The `IsResource` marker that `#[derive(Resource)]` registers, for hand-written resource impls.

use bevy::ecs::component::{Component, RequiredComponentsRegistrator};
use bevy::ecs::resource::IsResource;

/// The body of `Component::register_required_components` for a resource type `T`, as the derive
/// generated it (bevy_ecs_macros 0.20.1, `resource.rs`): the resource's component id, and the
/// `IsResource` marker that Bevy 0.20 requires on the entity that holds the resource.
pub fn register_resource_marker<T: Component>(
    required_components: &mut RequiredComponentsRegistrator,
) {
    let resource_component_id = if let Some(id) = required_components
        .components_registrator()
        .component_id::<T>()
    {
        id
    } else {
        required_components
            .components_registrator()
            .register_component::<T>()
    };
    required_components
        .register_required::<IsResource>(move || IsResource::new(resource_component_id));
}
