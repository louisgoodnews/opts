//! Runtime repaint switching (M-0032): the base texture of a loaded vehicle's materials is
//! swapped in place, so the repaint changes without reloading the vehicle's meshes.

use std::collections::HashMap;

use bevy::asset::{AssetId, Assets, Handle};
use bevy::image::Image;
use bevy::pbr::StandardMaterial;

/// Replaces the base-colour texture of each material in `parts` that shows an image listed in
/// `from`, with the image `from` maps it to. `from` maps the image shown now (the previous
/// repaint's or the default's) to the image of the new repaint.
///
/// Materials showing any other image, or none, are left alone; the handles of the parts do not
/// change. Returns how many materials changed.
pub fn swap_base_textures(
    materials: &mut Assets<StandardMaterial>,
    parts: &[Handle<StandardMaterial>],
    from: &HashMap<AssetId<Image>, Handle<Image>>,
) -> usize {
    let mut changed = 0;
    for handle in parts {
        let Some(mut material) = materials.get_mut(handle.id()) else {
            continue;
        };
        let Some(shown) = material.base_color_texture.as_ref().map(Handle::id) else {
            continue;
        };
        let Some(next) = from.get(&shown) else {
            continue;
        };
        material.base_color_texture = Some(next.clone());
        changed += 1;
    }
    changed
}

#[cfg(test)]
#[path = "repaint_swap/tests/unit.rs"]
mod tests;
