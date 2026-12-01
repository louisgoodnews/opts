//! What the sound engine reports: the emitter list and the counts behind `audio.state`.

use super::*;

/// One emitter as the statistics list it.
#[derive(Debug, Clone, PartialEq)]
pub struct EmitterReport {
    /// The entity.
    pub entity: Entity,
    /// Computed level (source × distance × bus × master).
    pub gain: f32,
    /// Metres from the listener (`None` for a source that is not spatial).
    pub distance: Option<f32>,
    /// Whether it has a playing voice.
    pub voice: bool,
    /// The bus.
    pub bus: SoundBus,
    /// Where it is (Bevy world metres), when it has a position.
    pub position: Option<Vec3>,
}

/// What the engine did last frame.
#[derive(Debug, Clone, Default)]
pub struct AudioStats {
    /// All emitters.
    pub emitters: usize,
    /// Emitters loud enough to be heard.
    pub audible: usize,
    /// Emitters with a voice.
    pub voices: usize,
    /// Audible emitters left without a voice by the budget.
    pub virtualized: usize,
    /// Voices whose sink exists (the sound card accepted them).
    pub playing: usize,
    /// The listener's position, if there is one.
    pub listener: Option<Vec3>,
    /// The loudest emitters (at most 16).
    pub top: Vec<EmitterReport>,
}

impl opts_bevy_core::bevy::ecs::component::Component for AudioStats {
    const STORAGE_TYPE: opts_bevy_core::bevy::ecs::component::StorageType =
        opts_bevy_core::bevy::ecs::component::StorageType::SparseSet;
    type Mutability = opts_bevy_core::bevy::ecs::component::Mutable;

    fn register_required_components(
        _component_id: opts_bevy_core::bevy::ecs::component::ComponentId,
        required_components: &mut opts_bevy_core::bevy::ecs::component::RequiredComponentsRegistrator,
    ) {
        opts_bevy_core::resource_marker::register_resource_marker::<Self>(required_components);
    }

    fn clone_behavior() -> opts_bevy_core::bevy::ecs::component::ComponentCloneBehavior {
        opts_bevy_core::bevy::ecs::component::ComponentCloneBehavior::clone::<Self>()
    }
}

impl opts_bevy_core::bevy::ecs::resource::Resource for AudioStats {}
