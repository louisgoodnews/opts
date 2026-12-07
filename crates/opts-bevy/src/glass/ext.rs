//! The glass material extension (M-0175, ISS-132): window glass shades without screen-space
//! ambient occlusion.
//!
//! Bevy's SSAO is applied to every PBR fragment, and blended glass writes no depth, so the
//! occlusion at a pane is read from whatever is behind it and shows as speckle. The extension's
//! fragment shader sets the PBR occlusion terms to 1 after the standard material is built, so a
//! pane is lit as if no occlusion applied. Nothing about the depth buffer changes.
//!
//! [`GlassExtension::ao_ignore`] switches the override (1.0 on, 0.0 off). The shader is
//! registered by [`GlassExtPlugin`]; routing the registered glass to [`GlassMaterial`] is ISS-132
//! story 1.2 and is not done here.

use bevy::asset::{load_internal_asset, uuid_handle, Asset};
use bevy::pbr::{ExtendedMaterial, MaterialExtension, StandardMaterial};
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

/// The glass shader's handle (the extension's fragment shader).
const SHADER: Handle<Shader> = uuid_handle!("6f707473-676c-6173-7361-6f0000000001");

/// The extension data: the occlusion switch, and the light-map emission of a pane whose light map
/// is driven by a script variable (ISS-142 story 1.3, light-mapped glass).
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub struct GlassExtension {
    /// `x` is 1.0 when the pane ignores screen-space ambient occlusion, 0.0 to keep it.
    /// A `Vec4` to match the shader's `vec4` uniform (as the ground material does).
    #[uniform(120)]
    pub ao_ignore: Vec4,
    /// `x` is the light-map emission scale (the driver's factor times its gain). 0 adds nothing.
    #[uniform(121)]
    pub light: Vec4,
    /// The light map, the same image as the base material's emissive texture. The shader adds it
    /// times `light.x`, because the base emissive colour is black for a light-mapped part.
    #[texture(122)]
    #[sampler(123)]
    pub emissive: Option<Handle<Image>>,
}

impl Default for GlassExtension {
    fn default() -> Self {
        Self {
            ao_ignore: Vec4::new(1.0, 0.0, 0.0, 0.0),
            light: Vec4::ZERO,
            emissive: None,
        }
    }
}

impl MaterialExtension for GlassExtension {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

/// Window glass: a standard PBR material with the occlusion override.
pub type GlassMaterial = ExtendedMaterial<StandardMaterial, GlassExtension>;

/// Registers the glass shader and the glass material type (its `Assets` store exists from now on;
/// no part uses it until the routing story lands).
#[derive(Default)]
pub struct GlassExtPlugin;

impl Plugin for GlassExtPlugin {
    fn build(&self, app: &mut App) {
        // Headless apps (no shader assets, as in the loader's unit tests) build no glass copies:
        // the loader keeps every part on the standard material, as it does without a glass store.
        if !app
            .world()
            .contains_resource::<bevy::asset::Assets<Shader>>()
        {
            return;
        }
        load_internal_asset!(app, SHADER, "../shaders/glass_ao.wesl", Shader::from_wesl);
        app.add_plugins(bevy::pbr::MaterialPlugin::<GlassMaterial>::default());
    }
}

/// The glass copies already made, by the id of their standard base material (ISS-137): a base
/// that several parts share gets one copy, and a respawn reuses it.
#[derive(Default, Debug)]
pub struct GlassCopyPool(
    std::collections::HashMap<AssetId<StandardMaterial>, Handle<GlassMaterial>>,
);

impl GlassCopyPool {
    /// The copy of `base`: the pooled one, or the one `make` builds (and pools) when there is none.
    /// `make` returning `None` pools nothing.
    pub fn get_or_add(
        &mut self,
        base: AssetId<StandardMaterial>,
        make: impl FnOnce() -> Option<Handle<GlassMaterial>>,
    ) -> Option<Handle<GlassMaterial>> {
        if let Some(copy) = self.0.get(&base) {
            return Some(copy.clone());
        }
        let copy = make()?;
        self.0.insert(base, copy.clone());
        Some(copy)
    }

    /// How many copies are pooled.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether no copy is pooled.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shader source, as compiled in.
    const SOURCE: &str = include_str!("../shaders/glass_ao.wesl");

    #[test]
    fn the_default_switches_the_override_on() {
        assert_eq!(GlassExtension::default().ao_ignore.x, 1.0);
    }

    #[test]
    fn the_shader_sets_both_occlusion_terms_to_one_when_switched_on() {
        assert!(
            SOURCE.contains("diffuse_occlusion = vec3<f32>(1.0)"),
            "diffuse term"
        );
        assert!(SOURCE.contains("specular_occlusion = 1.0"), "specular term");
        assert!(SOURCE.contains("glass_ao.x > 0.5"), "the switch is read");
    }

    #[test]
    fn the_shader_runs_the_override_after_the_standard_input() {
        let input = SOURCE
            .find("pbr_input_from_standard_material(in")
            .expect("input call");
        let set = SOURCE
            .find("diffuse_occlusion = vec3<f32>(1.0)")
            .expect("override");
        assert!(input < set, "the override must follow the standard input");
    }

    #[test]
    fn the_shader_adds_the_light_map_when_the_driver_sets_it() {
        // ISS-142: the light map is the extension's texture at 122, scaled by the uniform at 121.
        assert!(SOURCE.contains("@binding(121) var<uniform> glass_light"));
        assert!(SOURCE.contains("@binding(122) var glass_emissive"));
        assert!(SOURCE.contains("@binding(123) var glass_emissive_sampler"));
        assert!(
            SOURCE.contains("if (glass_light.x > 0.0)"),
            "the switch is read"
        );
        let input = SOURCE
            .find("pbr_input_from_standard_material(in")
            .expect("input call");
        let lit = SOURCE.find("glass_light.x > 0.0").expect("light term");
        assert!(input < lit, "the light map must follow the standard input");
    }

    #[test]
    fn the_default_extension_adds_no_light() {
        let ext = GlassExtension::default();
        assert_eq!(ext.light, Vec4::ZERO);
        assert!(ext.emissive.is_none());
    }

    #[test]
    fn the_pool_makes_one_copy_per_base_and_reuses_it() {
        use bevy::asset::uuid::Uuid;
        let mut pool = GlassCopyPool::default();
        let base = AssetId::<StandardMaterial>::Uuid {
            uuid: Uuid::from_u128(7),
        };
        let mut made = 0;
        let mut make = || {
            made += 1;
            Some(Handle::<GlassMaterial>::Uuid(
                Uuid::from_u128(100 + made as u128),
                Default::default(),
            ))
        };
        let first = pool.get_or_add(base, &mut make).expect("first copy");
        let second = pool.get_or_add(base, &mut make).expect("pooled copy");
        assert_eq!(first, second);
        assert_eq!(made, 1, "the second part must not build a copy");
        assert_eq!(pool.len(), 1);
    }

    #[test]
    fn a_failed_make_pools_nothing() {
        let mut pool = GlassCopyPool::default();
        let base = AssetId::<StandardMaterial>::Uuid {
            uuid: bevy::asset::uuid::Uuid::from_u128(8),
        };
        assert!(pool.get_or_add(base, || None).is_none());
        assert!(pool.is_empty());
    }
}
