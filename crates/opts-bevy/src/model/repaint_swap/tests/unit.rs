//! Unit tests of `opts-bevy/src/model/repaint_swap.rs`.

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
