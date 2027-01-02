//! Unit tests of `opts-bevy/src/glass/ext.rs`.

use super::*;

/// The shader source, as compiled in.
const SOURCE: &str = include_str!("../../../shaders/glass_ao.wesl");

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
    // OPTS-142: the light map is the extension's texture at 122, scaled by the uniform at 121.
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
    let first = pool
        .get_or_add(base, || Some((1, 1)), &mut make)
        .expect("first copy");
    let second = pool
        .get_or_add(base, || None, &mut make)
        .expect("pooled copy");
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
    assert!(pool.get_or_add(base, || Some((2, 2)), || None).is_none());
    assert!(pool.is_empty());
}
