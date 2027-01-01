//! Scales the emission of light-map materials by the owners' script variables.

use super::*;
use crate::glass::ext::GlassMaterial;

/// The light factor of a binding now (`0..=MAX_BRIGHTNESS`): the night for `NightlightA`, which
/// vehicle scripts do not own (the environment clock answers it, as for scenery), and the owner's
/// variable otherwise. `None` when the owner has no script engine to answer the variable.
fn light_factor(
    binding: &LightMapBinding,
    scripts: Option<&VehicleScripts>,
    table: Option<&AiVariables>,
    clock: Option<&crate::scenery_runtime::SceneryClock>,
) -> Option<f32> {
    if binding
        .variable
        .eq_ignore_ascii_case(crate::scenery_runtime::NIGHT_VARIABLE)
    {
        return Some(clock.map_or(0.0, |c| f32::from(u8::from(c.night))));
    }
    let engine = VariableSource::of(scripts, table)?;
    Some(engine.get(&binding.variable).clamp(0.0, MAX_BRIGHTNESS))
}

/// Scales light-map emission by the owners' script variables.
pub fn vehicle_light_map_system(
    mut parts: Query<(&mut LightMapBinding, &mut MeshMaterial3d<StandardMaterial>)>,
    vehicles: Query<(Option<&VehicleScripts>, Option<&AiVariables>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    clock: Option<Res<crate::scenery_runtime::SceneryClock>>,
) {
    for (mut binding, mut material) in &mut parts {
        let Ok((scripts, table)) = vehicles.get(binding.owner) else {
            continue;
        };
        let Some(f) = light_factor(&binding, scripts, table, clock.as_deref()) else {
            continue;
        };
        if f == binding.applied {
            continue;
        }
        if !binding.private {
            let Some(copy) = materials.get(&material.0).cloned() else {
                continue;
            };
            material.0 = materials.add(copy);
            binding.private = true;
        }
        if let Some(mut m) = materials.get_mut(&material.0) {
            let gain = f * LIGHT_MAP_GAIN;
            m.emissive = LinearRgba::rgb(gain, gain, gain);
        }
        binding.applied = f;
    }
}

/// OPTS-142: the light map of a glass part, whose material is the glass copy. The copy is made
/// private on first change (as the standard material is), and the factor goes to its extension,
/// which the glass shader adds to the pane's emission.
pub fn glass_light_map_system(
    mut parts: Query<(&mut LightMapBinding, &mut MeshMaterial3d<GlassMaterial>)>,
    vehicles: Query<(Option<&VehicleScripts>, Option<&AiVariables>)>,
    glass: Option<ResMut<Assets<GlassMaterial>>>,
    clock: Option<Res<crate::scenery_runtime::SceneryClock>>,
) {
    let Some(mut glass) = glass else {
        return;
    };
    for (mut binding, mut material) in &mut parts {
        let Ok((scripts, table)) = vehicles.get(binding.owner) else {
            continue;
        };
        let Some(f) = light_factor(&binding, scripts, table, clock.as_deref()) else {
            continue;
        };
        if f == binding.applied {
            continue;
        }
        if !binding.private {
            let Some(copy) = glass.get(&material.0).cloned() else {
                continue;
            };
            material.0 = glass.add(copy);
            binding.private = true;
        }
        if let Some(mut m) = glass.get_mut(&material.0) {
            m.extension.light = Vec4::new(f * LIGHT_MAP_GAIN, 0.0, 0.0, 0.0);
        }
        binding.applied = f;
    }
}
