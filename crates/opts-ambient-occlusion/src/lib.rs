//! Ambient occlusion of the main camera (M-0122): the `graphics.ao` setting, `off` (the default)
//! or `on`.
//!
//! * [`ao_for`] is the pure mapping from the mode and the anti-aliasing mode to the camera's
//!   [`ScreenSpaceAmbientOcclusion`]. Bevy's SSAO is skipped unless `Msaa::Off`, so `on` is
//!   granted only with `smaa` or `off` anti-aliasing. With the default `msaa4` the mode has no
//!   effect, and the picture stays today's.
//! * [`sync_ambient_occlusion`] keeps the component on [`MainCamera`] only. The mirror,
//!   reflection and door cameras never receive it.
//!
//! The frame-time cost and the contact darkening are not measured here (M-0122 card, Notes).

use opts_anti_alias::AaMode;
use opts_bevy::bevy::pbr::ScreenSpaceAmbientOcclusion;
use opts_bevy::bevy::prelude::*;
use opts_bevy::MainCamera;

/// The ambient occlusion mode the setting holds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AoMode {
    /// No ambient occlusion (the default; today's picture).
    #[default]
    Off,
    /// Screen-space ambient occlusion, when the anti-aliasing allows it.
    On,
}

impl opts_bevy::bevy::ecs::component::Component for AoMode {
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

impl opts_bevy::bevy::ecs::resource::Resource for AoMode {}

impl AoMode {
    /// Every mode, in the order of the settings list.
    pub const ALL: [Self; 2] = [Self::Off, Self::On];

    /// The protocol and saved text of the mode.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::On => "on",
        }
    }

    /// The mode of a text, `None` for an unknown text.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|m| m.name() == text.trim())
    }
}

/// The occlusion component the mode asks for under the anti-aliasing `aa`, `None` when the
/// picture must not have it: the mode is off, or `aa` is MSAA (SSAO needs `Msaa::Off`).
#[must_use]
pub fn ao_for(mode: AoMode, aa: AaMode) -> Option<ScreenSpaceAmbientOcclusion> {
    match (mode, aa) {
        (AoMode::On, AaMode::Off | AaMode::Smaa) => Some(ScreenSpaceAmbientOcclusion::default()),
        _ => None,
    }
}

/// The main camera's entity and its current occlusion component.
type MainCameraAo = (Entity, Option<&'static ScreenSpaceAmbientOcclusion>);

/// Keeps [`ScreenSpaceAmbientOcclusion`] on [`MainCamera`] equal to [`ao_for`].
pub fn sync_ambient_occlusion(
    mode: Res<AoMode>,
    aa: Res<AaMode>,
    cameras: Query<MainCameraAo, With<MainCamera>>,
    mut commands: Commands,
) {
    let want = ao_for(*mode, *aa);
    for (entity, have) in &cameras {
        match (want.as_ref(), have) {
            (Some(wanted), Some(current)) if current == wanted => {}
            (Some(wanted), _) => {
                commands.entity(entity).insert(wanted.clone());
            }
            (None, Some(_)) => {
                commands
                    .entity(entity)
                    .remove::<ScreenSpaceAmbientOcclusion>();
            }
            (None, None) => {}
        }
    }
}

/// Registers [`AoMode`] and [`sync_ambient_occlusion`].
#[derive(Default)]
pub struct AmbientOcclusionPlugin;

impl Plugin for AmbientOcclusionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AoMode>()
            .add_systems(Update, sync_ambient_occlusion);
    }
}
