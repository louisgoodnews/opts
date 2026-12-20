//! ISS-144: the light map of a scenery part that is window glass. The glass copy takes the
//! brightness in its light input, as vehicle glass does (ISS-142); the copy-on-write rule is the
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
mod tests {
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
}
