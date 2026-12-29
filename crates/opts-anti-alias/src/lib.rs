//! Anti-aliasing of the main camera (M-0122): the `graphics.aa` setting, `off`, `msaa4` (the
//! default, Bevy's MSAA 4x as the game has always drawn it) or `smaa`.
//!
//! * [`AaMode::components`] is the pure mapping to the camera's [`Msaa`] sample count and whether
//!   [`Smaa`] is on. SMAA needs `Msaa::Off`, so `smaa` sets both.
//! * [`sync_anti_alias`] keeps those components on [`MainCamera`] only. The mirror, reflection and
//!   door cameras keep their own `Msaa::Off`.
//!
//! The frame-time cost of each mode is not measured here (M-0122 card, Notes).

use opts_bevy::bevy::anti_alias::smaa::Smaa;
use opts_bevy::bevy::prelude::*;
use opts_bevy::MainCamera;

/// The anti-aliasing mode the setting holds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AaMode {
    /// No anti-aliasing (`Msaa::Off`, no SMAA).
    Off,
    /// MSAA 4x, the default.
    #[default]
    Msaa4,
    /// Subpixel morphological anti-aliasing (`Msaa::Off` and the [`Smaa`] component).
    Smaa,
}

impl opts_bevy::bevy::ecs::component::Component for AaMode {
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
        opts_bevy::bevy::ecs::component::ComponentCloneBehavior::Default
    }
}

impl opts_bevy::bevy::ecs::resource::Resource for AaMode {}

impl AaMode {
    /// Every mode, in the order of the settings list.
    pub const ALL: [Self; 3] = [Self::Off, Self::Msaa4, Self::Smaa];

    /// The protocol and saved text of the mode.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Msaa4 => "msaa4",
            Self::Smaa => "smaa",
        }
    }

    /// The mode of a text, `None` for an unknown text.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|m| m.name() == text.trim())
    }

    /// The camera's sample count and whether [`Smaa`] is on.
    #[must_use]
    pub const fn components(self) -> (Msaa, bool) {
        match self {
            Self::Off => (Msaa::Off, false),
            Self::Msaa4 => (Msaa::Sample4, false),
            Self::Smaa => (Msaa::Off, true),
        }
    }
}

/// The main camera's entity, its current sample count and whether it has [`Smaa`].
type MainCameraAa = (Entity, Option<&'static Msaa>, Has<Smaa>);

/// Keeps the [`Msaa`] and [`Smaa`] components of [`MainCamera`] equal to [`AaMode::components`].
pub fn sync_anti_alias(
    mode: Res<AaMode>,
    cameras: Query<MainCameraAa, With<MainCamera>>,
    mut commands: Commands,
) {
    let (msaa, smaa) = mode.components();
    for (entity, have, has_smaa) in &cameras {
        if have != Some(&msaa) {
            commands.entity(entity).insert(msaa);
        }
        if smaa != has_smaa {
            if smaa {
                commands.entity(entity).insert(Smaa::default());
            } else {
                commands.entity(entity).remove::<Smaa>();
            }
        }
    }
}

/// Registers [`AaMode`] and [`sync_anti_alias`].
#[derive(Default)]
pub struct AntiAliasPlugin;

impl Plugin for AntiAliasPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AaMode>()
            .add_systems(Update, sync_anti_alias);
    }
}
