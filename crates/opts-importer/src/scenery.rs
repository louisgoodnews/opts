//! Scenery scan: parses one `.sco` file with `opts-omsi` and returns the [`SceneryRecord`] that
//! the catalogue and the importer read (friendly name, meshes, materials, lights, surface flags
//! and referenced files). The light and base-surface copies are in `light` and `surface`.

mod crossing;
mod data;
mod light;
mod mesh_copy;
mod methods;
mod path;
mod signal;
mod surface;

pub use crossing::{bent_parsed_scenery, bent_scenery, crossing_ground_faces_of};
pub use data::{
    attachment_from_sco, bounding_box_from_sco, ctc_from_sco, text_texture_from_sco, tree_from_sco,
};
pub use light::light_from_sco;
use mesh_copy::{map_light, mesh_ref};
pub use methods::{is_depot_place, is_editor_only, mesh_in_game};
pub use path::{helper_from_sco, parsed_helper, parsed_path, path_from_sco};
pub use signal::{parsed_signal_group, signal_group_from_sco};
pub(crate) use surface::parsed_base_surface;
pub use surface::{base_surface_from_parsed, base_surface_from_records};

use opts_model::SceneryRecord;
use opts_omsi::formats::scenery::SceneryObject;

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
        groups: sco.groups.clone(),
        complexity: sco.complexity,
        only_editor: sco.only_editor,
        depot: sco.depot,
        joinable: sco.joinable,
        is_help_arrow: sco.is_help_arrow,
        fixed: sco.fixed,
        no_collision: sco.no_collision,
        no_shadow: sco.no_shadow,
        render_type: sco.render_type.clone(),
        night_map_mode: sco.night_map_mode,
        light_map_mapping: sco.light_map_mapping,
        detail_factor: sco.detail_factor,
        no_distance_check: sco.no_distance_check,
        is_traffic_light: sco.is_traffic_light,
        cog: sco.cog.map(|c| c.to_array()),
        crashmode_pole: sco.crashmode_pole,
        passenger_cabin: sco.passenger_cabin.clone(),
        warnings: sco.warnings.clone(),
    }
}

#[cfg(test)]
mod data_parity_tests;
#[cfg(test)]
mod material_tests;
#[cfg(test)]
mod methods_tests;
#[cfg(test)]
mod path_tests;
#[cfg(test)]
mod scalar_parity_tests;
#[cfg(test)]
mod signal_tests;
#[cfg(test)]
#[path = "scenery/tests/unit.rs"]
mod tests;
