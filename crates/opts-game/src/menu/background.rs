//! Map picture decoding and the contrast scrim over it.

use bevy::asset::RenderAssetUsages;
use bevy::color::Alpha;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use opts_gui::theme::color::ColorRole;
use opts_gui::theme::{luminance_stats, scrim_for_text, ImageLuminance, MaterialTheme};
use std::path::Path;

/// The contrast scrim over the background picture. It carries the picture's lightness statistics;
/// [`sync_menu_scrim`] derives its colour and strength from them and from the theme, so text keeps
/// 4.5:1 over bright and dark pictures alike.
#[derive(Component, Debug, Clone, Copy)]
pub struct MenuBackgroundScrim(pub ImageLuminance);

/// Text roles that sit directly on the picture (the title and the quieter lines below it).
const TEXT_ON_PICTURE: [ColorRole; 2] = [ColorRole::OnSurface, ColorRole::OnSurfaceVariant];

/// The scrim colour for a picture: the strongest of the veils the text roles need.
pub fn menu_scrim_color(theme: &MaterialTheme, stats: ImageLuminance) -> Color {
    TEXT_ON_PICTURE
        .into_iter()
        .map(|role| scrim_for_text(&theme.scheme, role, stats, 4.5, 0.25))
        .max_by(|a, b| a.alpha().total_cmp(&b.alpha()))
        .unwrap_or(Color::BLACK.with_alpha(0.5))
}

/// Recomputes the scrim colour when the theme changes or a scrim appears.
pub fn sync_menu_scrim(
    theme: Res<MaterialTheme>,
    mut scrims: Query<(Ref<MenuBackgroundScrim>, &mut BackgroundColor)>,
) {
    for (scrim, mut bg) in &mut scrims {
        if theme.is_changed() || scrim.is_added() {
            bg.0 = menu_scrim_color(&theme, scrim.0);
        }
    }
}

/// A decoded `picture.jpg`: RGBA pixels and the lightness statistics the scrim needs. Plain
/// data, so it can be produced on a worker thread.
#[derive(Debug, Clone)]
pub struct DecodedPicture {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// RGBA8 pixels.
    pub rgba: Vec<u8>,
    /// Lightness statistics for the contrast scrim.
    pub stats: ImageLuminance,
}

/// Reads and decodes `picture.jpg` of a map folder. Takes tens of milliseconds for a large
/// picture: call it from a worker thread only (M-0088).
pub fn decode_map_picture(dir: &Path) -> Option<DecodedPicture> {
    let picture_path = dir.join("picture.jpg");
    if !picture_path.exists() {
        tracing::warn!(path = ?picture_path, "Map picture.jpg does not exist");
        return None;
    }
    match image::open(&picture_path) {
        Ok(dyn_img) => {
            let rgba = dyn_img.to_rgba8();
            let (width, height) = rgba.dimensions();
            let stats = luminance_stats(rgba.as_raw(), 4);
            Some(DecodedPicture {
                width,
                height,
                rgba: rgba.into_raw(),
                stats,
            })
        }
        Err(err) => {
            tracing::warn!(
                err = ?err,
                path = ?picture_path,
                "Failed to decode map picture.jpg; falling back to solid surface"
            );
            None
        }
    }
}

/// Puts a decoded picture into the image assets.
pub fn upload_picture(
    pic: DecodedPicture,
    images: &mut Assets<Image>,
) -> (Handle<Image>, ImageLuminance) {
    let image = Image::new(
        Extent3d {
            width: pic.width,
            height: pic.height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pic.rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    (images.add(image), pic.stats)
}

#[cfg(test)]
#[path = "background/tests/unit.rs"]
mod tests;
