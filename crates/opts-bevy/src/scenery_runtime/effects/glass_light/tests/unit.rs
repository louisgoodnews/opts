//! Unit tests of `opts-bevy/src/scenery_runtime/effects/glass_light.rs`.

use super::*;
use crate::glass::ext::GlassExtension;

fn glass_asset(light: f32) -> GlassMaterial {
    let mut m = GlassMaterial {
        base: StandardMaterial::default(),
        extension: GlassExtension::default(),
    };
    m.extension.light = Vec4::new(light, 0.0, 0.0, 0.0);
    m
}

fn binding(in_place: bool) -> SceneryLightMap {
    SceneryLightMap {
        var: VarRef::One,
        in_place,
        applied: f32::NAN,
    }
}

#[test]
fn a_shared_copy_is_split_before_its_light_changes() {
    let mut glass = Assets::<GlassMaterial>::default();
    let shared = glass.add(glass_asset(0.0));
    let mut material = MeshMaterial3d(shared.clone());
    let mut b = binding(false);
    apply(&mut b, &mut material, Some(&mut glass), 2.0);
    assert_ne!(material.0, shared, "the part got its own copy");
    assert_eq!(
        glass.get(&shared).unwrap().extension.light.x,
        0.0,
        "the shared copy is unchanged"
    );
    assert_eq!(
        glass.get(&material.0).unwrap().extension.light.x,
        2.0 * LIGHT_MAP_GAIN
    );
    assert!(b.in_place);
}

#[test]
fn an_owned_copy_changes_in_place() {
    let mut glass = Assets::<GlassMaterial>::default();
    let own = glass.add(glass_asset(0.0));
    let mut material = MeshMaterial3d(own.clone());
    let mut b = binding(true);
    apply(&mut b, &mut material, Some(&mut glass), 1.5);
    assert_eq!(material.0, own, "no new copy");
    assert_eq!(
        glass.get(&own).unwrap().extension.light.x,
        1.5 * LIGHT_MAP_GAIN
    );
}

#[test]
fn an_unchanged_brightness_does_nothing() {
    let mut glass = Assets::<GlassMaterial>::default();
    let shared = glass.add(glass_asset(0.0));
    let mut material = MeshMaterial3d(shared.clone());
    let mut b = binding(false);
    b.applied = 1.0;
    apply(&mut b, &mut material, Some(&mut glass), 1.0);
    assert_eq!(material.0, shared, "no copy for an unchanged level");
}

#[test]
fn no_glass_store_changes_nothing() {
    let shared = Handle::<GlassMaterial>::default();
    let mut material = MeshMaterial3d(shared.clone());
    let mut b = binding(false);
    apply(&mut b, &mut material, None, 1.0);
    assert_eq!(material.0, shared);
    assert!(b.applied.is_nan());
}
