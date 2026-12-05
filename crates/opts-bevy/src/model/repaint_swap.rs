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
mod tests {
    use super::*;

    fn textured(
        materials: &mut Assets<StandardMaterial>,
        image: &Handle<Image>,
    ) -> Handle<StandardMaterial> {
        materials.add(StandardMaterial {
            base_color_texture: Some(image.clone()),
            ..Default::default()
        })
    }

    fn shown(
        materials: &Assets<StandardMaterial>,
        handle: &Handle<StandardMaterial>,
    ) -> Option<AssetId<Image>> {
        materials
            .get(handle.id())
            .and_then(|m| m.base_color_texture.as_ref().map(Handle::id))
    }

    #[test]
    fn a_material_swap_changes_the_repaint_and_keeps_the_part_handles() {
        let mut images = Assets::<Image>::default();
        let default = images.add(Image::default());
        let repaint = images.add(Image::default());
        let mut materials = Assets::<StandardMaterial>::default();
        let body = textured(&mut materials, &default);
        let untextured = materials.add(StandardMaterial::default());
        let parts = vec![body.clone(), untextured.clone()];
        let from = HashMap::from([(default.id(), repaint.clone())]);

        assert_eq!(swap_base_textures(&mut materials, &parts, &from), 1);

        assert_eq!(shown(&materials, &body), Some(repaint.id()));
        assert_eq!(shown(&materials, &untextured), None);
        assert_eq!(parts, vec![body, untextured]);
    }

    #[test]
    fn a_material_showing_another_image_is_left_alone() {
        let mut images = Assets::<Image>::default();
        let default = images.add(Image::default());
        let other = images.add(Image::default());
        let repaint = images.add(Image::default());
        let mut materials = Assets::<StandardMaterial>::default();
        let part = textured(&mut materials, &other);
        let from = HashMap::from([(default.id(), repaint.clone())]);

        assert_eq!(
            swap_base_textures(&mut materials, std::slice::from_ref(&part), &from),
            0
        );
        assert_eq!(shown(&materials, &part), Some(other.id()));
    }
}
