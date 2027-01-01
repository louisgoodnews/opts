//! OPTS-144: the light map of a scenery part that is window glass. The glass copy takes the
//! brightness in its light input, as vehicle glass does (OPTS-142); the copy-on-write rule is the
//! scenery one (`SceneryLightMap::in_place`).

use super::*;
use crate::glass::ext::GlassMaterial;
use crate::vehicle_lights::LIGHT_MAP_GAIN;

/// Sets the brightness `f` of a glass part's light map, copying its material first when the part
/// does not own one yet. A shared copy (`in_place`) is changed for every part that shares it.
pub(super) fn apply(
    binding: &mut SceneryLightMap,
    material: &mut MeshMaterial3d<GlassMaterial>,
    glass: Option<&mut Assets<GlassMaterial>>,
    f: f32,
) {
    let Some(glass) = glass else {
        return;
    };
    let f = f.clamp(0.0, MAX_BRIGHTNESS);
    if f == binding.applied {
        return;
    }
    if !binding.in_place {
        let Some(copy) = glass.get(&material.0).cloned() else {
            return;
        };
        material.0 = glass.add(copy);
        binding.in_place = true;
    }
    if let Some(mut m) = glass.get_mut(&material.0) {
        m.extension.light = Vec4::new(f * LIGHT_MAP_GAIN, 0.0, 0.0, 0.0);
    }
    binding.applied = f;
}

#[cfg(test)]
#[path = "glass_light/tests/unit.rs"]
mod tests;
