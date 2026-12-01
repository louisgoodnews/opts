//! The [`MainCamera`] marker: the one camera that shows the player's view (split out of `opts-bevy`).

/// The one camera that shows the player's view of the simulation.
///
/// Rule: every system that means "the player's view" (camera input and modes, sky dome and tile
/// streaming centres, traffic/pedestrian/rail spawn centres, minimap, LOD and light culling,
/// the look presets, HDR, reflections) queries `With<MainCamera>`, never `With<Camera3d>`.
/// `Camera3d` also marks auxiliary cameras (the reflection prototype's `MirrorCamera` renders
/// to a texture) and a query on it would find two cameras, move the wrong one or stop with a
/// `single()` error. Only code that deliberately means "any 3D camera" may query `Camera3d`, and it
/// says so in a comment.
///
/// Spawn exactly one entity with this marker per session (together with `Camera3d`).
#[derive(Debug, Clone, Copy, Default)]
pub struct MainCamera;

impl opts_bevy_core::bevy::ecs::component::Component for MainCamera {
    const STORAGE_TYPE: opts_bevy_core::bevy::ecs::component::StorageType =
        opts_bevy_core::bevy::ecs::component::StorageType::Table;
    type Mutability = opts_bevy_core::bevy::ecs::component::Mutable;

    fn clone_behavior() -> opts_bevy_core::bevy::ecs::component::ComponentCloneBehavior {
        opts_bevy_core::bevy::ecs::component::ComponentCloneBehavior::clone::<Self>()
    }
}
