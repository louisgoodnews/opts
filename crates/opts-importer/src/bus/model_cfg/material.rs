//! Materials of a mesh and their modifiers.

use opts_model::model_cfg::{
    BumpMapRecord, EnvMapRecord, FreeTexRecord, LightMapRecord, ModelMaterialRecord,
    TextureChangeRecord,
};
use opts_omsi::formats::vehicles::model::ModelMaterial;

/// One material with its modifiers.
pub(super) fn material(m: &ModelMaterial) -> ModelMaterialRecord {
    ModelMaterialRecord {
        texture: m.texture.clone(),
        slot_index: m.slot_index,
        alpha_mode: m.alpha_mode,
        alpha_scale_var: m.alpha_scale_var.clone(),
        tex_coord_trans_y_var: m.tex_coord_trans_y_var.clone(),
        env_map: m.env_map.as_ref().map(|e| EnvMapRecord {
            texture: e.texture.clone(),
            factor: e.factor,
        }),
        env_map_mask: m.env_map_mask.clone(),
        light_map: m.light_map.as_ref().map(|l| LightMapRecord {
            texture: l.texture.clone(),
            variable: l.variable.clone(),
        }),
        night_map: m.night_map.clone(),
        bump_map: m.bump_map.as_ref().map(|b| BumpMapRecord {
            texture: b.texture.clone(),
            factor: b.factor,
        }),
        trans_map: m.trans_map.clone(),
        text_texture_index: m.text_texture_index,
        script_texture_index: m.script_texture_index,
        free_tex: m.free_tex.as_ref().map(|f| FreeTexRecord {
            texture: f.texture.clone(),
            variable: f.variable.clone(),
        }),
        texture_changes: m
            .texture_changes
            .iter()
            .map(|c| TextureChangeRecord {
                texture: c.texture.clone(),
                index: c.index,
                variable: c.variable.clone(),
            })
            .collect(),
        no_z_write: m.no_z_write,
        no_z_check: m.no_z_check,
        clamp_addressing: m.clamp_addressing,
        unknown_modifiers: m.unknown_modifiers.clone(),
    }
}
