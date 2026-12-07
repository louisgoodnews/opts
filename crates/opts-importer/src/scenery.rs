//! Scenery scan: parses one `.sco` file with `opts-omsi` and returns the [`SceneryRecord`] that
//! the catalogue and the importer read (friendly name, meshes, materials, lights, surface flags
//! and referenced files). The light and base-surface copies are in [`light`] and [`surface`].

mod crossing;
mod data;
mod light;
mod path;
mod signal;
mod surface;

pub use crossing::{bent_parsed_scenery, bent_scenery, crossing_ground_faces_of};
pub use data::{
    attachment_from_sco, bounding_box_from_sco, ctc_from_sco, text_texture_from_sco, tree_from_sco,
};
pub use light::light_from_sco;
pub use path::{helper_from_sco, parsed_helper, parsed_path, path_from_sco};
pub use signal::{parsed_signal_group, signal_group_from_sco};
pub(crate) use surface::parsed_base_surface;
pub use surface::{base_surface_from_parsed, base_surface_from_records};

use opts_model::model_cfg::MeshVisibilityRecord;
use opts_model::{MapLightRecord, MaterialRef, MeshRef, SceneryRecord};
use opts_omsi::formats::scenery::{SceneryObject, ScoMaterial, ScoMesh};

use crate::bus::model_cfg::anim_from_model;

use crate::ScanError;

/// Parses the bytes of a `.sco` file into a [`SceneryRecord`].
///
/// # Errors
/// The bytes are not a readable scenery object.
pub fn scenery_from_bytes(bytes: &[u8]) -> Result<SceneryRecord, ScanError> {
    let sco = SceneryObject::parse(bytes).map_err(|e| ScanError(e.to_string()))?;
    Ok(scenery_from_object(&sco))
}

/// Converts a parsed scenery object into its native record.
#[must_use]
pub fn scenery_from_object(sco: &SceneryObject) -> SceneryRecord {
    SceneryRecord {
        friendly_name: sco.friendly_name.clone(),
        meshes: sco.meshes.iter().map(mesh_ref).collect(),
        collision_meshes: sco.collision_meshes.clone(),
        spline_profiles: sco
            .spline_helpers
            .iter()
            .map(|h| h.profile_file.clone())
            .collect(),
        scripts: sco.scripts.clone(),
        varnamelists: sco.varnamelists.clone(),
        stringvarnamelists: sco.stringvarnamelists.clone(),
        constfiles: sco.constfiles.clone(),
        sound: sco.sound.clone(),
        tree_texture: sco.tree.as_ref().map(|t| t.texture.clone()),
        tree: sco.tree.as_ref().map(tree_from_sco),
        bounding_box: sco.bounding_box.as_ref().map(bounding_box_from_sco),
        attachments: sco.attachments.iter().map(attachment_from_sco).collect(),
        switch_positions: sco.switch_positions,
        text_textures: sco
            .text_textures
            .iter()
            .map(text_texture_from_sco)
            .collect(),
        ctc: sco.ctc.as_ref().map(ctc_from_sco),
        ctc_textures: sco.ctc_textures.clone(),
        lights: sco.lights.iter().map(light_from_sco).collect(),
        surface: sco.surface,
        crossing_deformation: sco.crossing_deformation.clone(),
        no_map_lighting: sco.no_map_lighting,
        model_cfg: sco.model_cfg.clone(),
        carpark_p: sco.carpark_p,
        map_lights: sco.map_lights.iter().map(map_light).collect(),
        paths: sco.paths.iter().map(path_from_sco).collect(),
        spline_helpers: sco.spline_helpers.iter().map(helper_from_sco).collect(),
        abs_height: sco.abs_height,
        bus_stop: sco.bus_stop,
        traffic_light_groups: sco
            .traffic_light_groups
            .iter()
            .map(signal_group_from_sco)
            .collect(),
    }
}

/// One visual mesh with its materials.
fn mesh_ref(mesh: &ScoMesh) -> MeshRef {
    MeshRef {
        file: mesh.file.clone(),
        materials: mesh.materials.iter().map(material_ref).collect(),
        lod_threshold: mesh.lod_threshold,
        visible: mesh
            .visible
            .as_ref()
            .map(|(variable, expected_value)| MeshVisibilityRecord {
                variable: variable.clone(),
                expected_value: *expected_value,
            }),
        animations: mesh.animations.iter().map(anim_from_model).collect(),
        only_editor: mesh.only_editor,
        mouse_event: mesh.mouse_event.clone(),
        cast_shadow: mesh.cast_shadow,
        text_texture_indices: mesh.text_texture_indices.clone(),
    }
}

/// One `[maplight]` lamp, copied field by field.
fn map_light(l: &opts_omsi::formats::scenery::sco::ScoMapLight) -> MapLightRecord {
    MapLightRecord {
        position: l.position.to_array(),
        color: l.color.to_array(),
        radius: l.radius,
    }
}

/// The texture files of one material.
fn material_ref(m: &ScoMaterial) -> MaterialRef {
    MaterialRef {
        texture: m.texture.clone(),
        light_map: m.light_map.clone(),
        night_map: m.night_map.clone(),
        env_map_texture: m.env_map.as_ref().map(|(texture, _)| texture.clone()),
        material_index: m.material_index,
        alpha_mode: m.alpha_mode,
        light_map_variable: m.light_map_variable.clone(),
        trans_map: m.trans_map,
        text_texture: m.text_texture,
        env_map_factor: m.env_map.as_ref().map(|(_, factor)| *factor),
        env_map_mask: m.env_map_mask,
        no_z_write: m.no_z_write,
        no_z_check: m.no_z_check,
        free_tex: m.free_tex.clone(),
        matl_change: m.matl_change.clone(),
        alpha_scale: m.alpha_scale.clone(),
    }
}

#[cfg(test)]
mod data_parity_tests;
#[cfg(test)]
mod material_tests;
#[cfg(test)]
mod path_tests;
#[cfg(test)]
mod signal_tests;
#[cfg(test)]
mod tests;
