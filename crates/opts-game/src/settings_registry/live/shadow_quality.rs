//! The shadow quality presets (`graphics.shadows`, M-0091): how many cascades the sun's shadows
//! get, the shadow map size and the edge filter, or no shadows at all. `auto`, the default, takes
//! the preset the hardware profile recommends.

use bevy::light::{DirectionalLightShadowMap, ShadowFilteringMethod};
use bevy::prelude::*;
use opts_hardware::recommend::recommended_shadow_quality;
use opts_hardware::HardwareProfile;

use crate::hardware::HardwareState;
use crate::settings::GameSettings;

#[cfg(test)]
#[path = "shadow_quality/tests/unit.rs"]
mod tests;

/// The stored key of the shadow quality.
pub const SHADOWS_KEY: &str = "graphics.shadows";

/// Cascades kept on the sun while shadows are off (nothing is drawn with them then).
pub const FALLBACK_CASCADES: usize = 4;

/// What a shadow quality preset sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShadowPreset {
    /// Cascades of the sun's shadow map.
    pub cascades: usize,
    /// Width and height of each cascade in texels (a power of two).
    pub resolution: usize,
    /// How the shadow edges are filtered.
    pub filtering: ShadowFilteringMethod,
}

/// Whether shadows are drawn at all. The shadow carrier keeps the sun or the moon in this state.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShadowSwitch(pub bool);

impl Default for ShadowSwitch {
    fn default() -> Self {
        Self(true)
    }
}

/// The level a stored value means: `off`, `low`, `medium` or `high`. Anything else (`auto`, an
/// empty or unknown text) is the level the hardware profile recommends, `medium` without one.
#[must_use]
pub fn level_of(text: &str, hardware: Option<&HardwareProfile>) -> &'static str {
    match text {
        "off" => "off",
        "low" => "low",
        "medium" => "medium",
        "high" => "high",
        _ => hardware.map_or("medium", recommended_shadow_quality),
    }
}

/// The preset of a level: low uses two cascades of 1024 texels with the hardware 2x2 filter,
/// medium three of 2048 and high four of 4096, both with the Gaussian filter. `off` has none.
#[must_use]
pub fn preset_of(level: &str) -> Option<ShadowPreset> {
    let (cascades, resolution, filtering) = match level {
        "low" => (2, 1024, ShadowFilteringMethod::Hardware2x2),
        "medium" => (3, 2048, ShadowFilteringMethod::Gaussian),
        "high" => (4, 4096, ShadowFilteringMethod::Gaussian),
        _ => return None,
    };
    Some(ShadowPreset {
        cascades,
        resolution,
        filtering,
    })
}

/// The preset a stored value selects on this machine; `None` when shadows are off.
#[must_use]
pub fn preset_for(text: &str, hardware: Option<&HardwareProfile>) -> Option<ShadowPreset> {
    preset_of(level_of(text, hardware))
}

/// The hardware profile of the running game, when the probe has finished.
pub fn profile_of(hardware: Option<&HardwareState>) -> Option<&HardwareProfile> {
    hardware.and_then(|h| h.profile.as_ref())
}

/// `graphics.shadows`: the sun's shadow map size, the edge filter of the cameras and whether
/// shadows are drawn at all (the shadow carrier reads [`ShadowSwitch`]). The cascade count is set
/// with the shadow distance, in `sync_detail_distances`.
pub fn sync_shadow_quality(
    mut commands: Commands,
    settings: Res<GameSettings>,
    hardware: Option<Res<HardwareState>>,
    switch: Option<ResMut<ShadowSwitch>>,
    map: Option<ResMut<DirectionalLightShadowMap>>,
    cameras: Query<(Entity, Option<&ShadowFilteringMethod>), With<Camera3d>>,
) {
    let text = settings.raw(SHADOWS_KEY).unwrap_or_default();
    let preset = preset_for(&text, profile_of(hardware.as_deref()));
    if let Some(mut switch) = switch {
        let on = preset.is_some();
        if switch.0 != on {
            switch.0 = on;
        }
    }
    let Some(preset) = preset else { return };
    if let Some(mut map) = map {
        if map.size != preset.resolution {
            map.size = preset.resolution;
        }
    }
    for (entity, filter) in &cameras {
        if filter.copied() != Some(preset.filtering) {
            commands.entity(entity).insert(preset.filtering);
        }
    }
}
