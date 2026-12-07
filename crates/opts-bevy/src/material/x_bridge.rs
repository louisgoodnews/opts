//! DirectX `.x` material bridge: the record of an `.x` material as a Bevy [`StandardMaterial`]
//! (M-0177 S9b; split out of `material.rs` for the size rule).

use bevy::asset::Handle;
use bevy::color::{Color, LinearRgba};
use bevy::image::Image;
use bevy::pbr::StandardMaterial;
use bevy::prelude::AlphaMode;
use opts_model::XMaterialRecord;

use super::{emission_texture, specular_power_to_roughness, specular_to_reflectance};

/// Converts a Microsoft DirectX `.x` [`XMaterialRecord`] into a Bevy [`StandardMaterial`].
///
/// # Arguments
/// * `mat` - The DirectX `.x` material record.
/// * `texture_handle` - Optional asset handle to the resolved diffuse texture.
#[must_use]
pub fn x_material_to_standard_material(
    mat: &XMaterialRecord,
    texture_handle: Option<Handle<Image>>,
) -> StandardMaterial {
    let [r, g, b, a] = mat.diffuse;
    let base_color = Color::srgba(
        r.clamp(0.0, 1.0),
        g.clamp(0.0, 1.0),
        b.clamp(0.0, 1.0),
        a.clamp(0.0, 1.0),
    );

    let [er, eg, eb] = mat.emissive;
    let emissive = LinearRgba::new(er.max(0.0), eg.max(0.0), eb.max(0.0), 1.0);

    let perceptual_roughness = specular_power_to_roughness(mat.power);

    let alpha_mode = if a < 0.999 {
        AlphaMode::Blend
    } else {
        AlphaMode::Opaque
    };

    StandardMaterial {
        base_color,
        emissive_texture: emission_texture(emissive, texture_handle.as_ref()),
        base_color_texture: texture_handle,
        emissive,
        perceptual_roughness,
        reflectance: specular_to_reflectance(mat.specular),
        metallic: 0.0,
        alpha_mode,
        ..Default::default()
    }
}
