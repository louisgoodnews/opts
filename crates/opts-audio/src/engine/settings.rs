//! The volume settings of the sound engine: the percent settings and the bus gains they give.

use super::*;

/// The volume settings (percent) and limits; the game keeps it in step with its settings.
#[derive(Debug, Clone, PartialEq)]
pub struct AudioSettings {
    /// Sound on or off altogether.
    pub enabled: bool,
    /// Master volume, 0 to 100.
    pub master: f32,
    /// Effects bus, 0 to 100.
    pub effects: f32,
    /// Ambient bus, 0 to 100.
    pub ambient: f32,
    /// Vehicles bus, 0 to 100.
    pub vehicles: f32,
    /// Interface bus, 0 to 100.
    pub ui: f32,
    /// Most voices playing at once (the loudest win).
    pub max_voices: usize,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            master: 80.0,
            effects: 80.0,
            ambient: 60.0,
            vehicles: 80.0,
            ui: 60.0,
            max_voices: 32,
        }
    }
}

impl AudioSettings {
    /// The linear gain of a bus including the master volume.
    #[must_use]
    pub fn bus_gain(&self, bus: SoundBus) -> f32 {
        if !self.enabled {
            return 0.0;
        }
        let percent = match bus {
            SoundBus::Effects => self.effects,
            SoundBus::Ambient => self.ambient,
            SoundBus::Vehicles => self.vehicles,
            SoundBus::Ui => self.ui,
        };
        percent_to_gain(self.master) * percent_to_gain(percent)
    }
}

impl opts_bevy_core::bevy::ecs::component::Component for AudioSettings {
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

impl opts_bevy_core::bevy::ecs::resource::Resource for AudioSettings {}
