//! The mesh and material copies of a scenery object: one `[mesh]` with its `[matl]`s and the
//! `[maplight]` lamps, copied field by field from the parser (M-0177 S9e3, split from `scenery`).

use opts_model::model_cfg::MeshVisibilityRecord;
use opts_model::{MapLightRecord, MaterialRef, MeshRef};
use opts_omsi::formats::scenery::{ScoMaterial, ScoMesh};

use crate::bus::model_cfg::anim_from_model;

/// One visual mesh with its materials.
pub(super) fn mesh_ref(mesh: &ScoMesh) -> MeshRef {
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
pub(super) fn map_light(l: &opts_omsi::formats::scenery::sco::ScoMapLight) -> MapLightRecord {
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
