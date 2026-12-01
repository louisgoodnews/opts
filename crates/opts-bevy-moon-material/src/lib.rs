//! The moon disc material: the moon photograph with the terminator of the current phase
//! (`docs/src/architecture/lighting-system.md` section 5.5), drawn additively and cut out with a
//! circle because `Texture/mond.bmp` has no alpha and a light background.

use opts_bevy_core::bevy::asset::load_internal_asset;
use opts_bevy_core::bevy::pbr::{Material, MaterialPlugin};
use opts_bevy_core::bevy::prelude::*;
use opts_bevy_core::bevy::shader::ShaderRef;

mod bind_group;

const SHADER: Handle<Shader> =
    opts_bevy_core::bevy::asset::uuid_handle!("6f707473-6d6f-6f6e-6469-736300000001");

/// Brightness of the unlit part of the disc (earthshine), `0..=1`.
pub const EARTHSHINE: f32 = 0.03;

/// The moon disc material.
#[derive(Debug, Clone)]
pub struct MoonMaterial {
    /// `x` phase angle (radians, 0 full), `y` bright-limb direction (radians, counter-clockwise
    /// from the disc's right), `z` brightness, `w` earthshine.
    pub params: Vec4,
    /// The moon photograph.
    pub texture: Option<Handle<Image>>,
}

impl MoonMaterial {
    /// A material for a phase angle and limb direction in degrees and a brightness.
    #[must_use]
    pub fn new(
        texture: Option<Handle<Image>>,
        phase_angle_deg: f32,
        bright_limb_deg: f32,
        brightness: f32,
    ) -> Self {
        Self {
            params: Vec4::new(
                phase_angle_deg.to_radians(),
                bright_limb_deg.to_radians(),
                brightness,
                EARTHSHINE,
            ),
            texture,
        }
    }
}

impl Material for MoonMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }
}

/// Registers the shader and the material type.
#[derive(Default)]
pub struct MoonMaterialPlugin;

impl Plugin for MoonMaterialPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(app, SHADER, "shaders/moon_disc.wesl", Shader::from_wesl);
        app.add_plugins(MaterialPlugin::<MoonMaterial>::default());
    }
}

impl opts_bevy_core::bevy::asset::Asset for MoonMaterial {}

impl opts_bevy_core::bevy::asset::VisitAssetDependencies for MoonMaterial {
    fn visit_dependencies(
        &self,
        visit: &mut impl FnMut(opts_bevy_core::bevy::asset::UntypedAssetId),
    ) {
        if let Some(texture) = &self.texture {
            visit(texture.id().untyped());
        }
    }
}

impl opts_bevy_core::bevy::reflect::TypePath for MoonMaterial {
    fn type_path() -> &'static str {
        concat!(module_path!(), "::MoonMaterial")
    }

    fn short_type_path() -> &'static str {
        "MoonMaterial"
    }

    fn type_ident() -> Option<&'static str> {
        Some("MoonMaterial")
    }

    fn crate_name() -> Option<&'static str> {
        Some("opts_bevy_moon_material")
    }

    fn module_path() -> Option<&'static str> {
        Some(module_path!())
    }
}
