//! The model configuration record (M-0177 S3a): a field-by-field copy of a parsed `model.cfg`.
//!
//! The caller reads the file and passes its bytes (or an already parsed model). The bus record
//! never reads `model.cfg` itself: a manifest only names it (R1).

use opts_model::model_cfg::{ModelAnimRecord, ModelLodRecord, ModelMeshRecord};
use opts_model::ModelConfigRecord;
use opts_omsi::formats::vehicles::model::{ModelAnim, ModelConfig, ModelLod, ModelMesh};

use crate::ScanError;

mod anim;
mod lights;
mod material;
mod mesh;
mod texture;

#[cfg(test)]
#[path = "model_cfg/tests/unit.rs"]
mod tests;

/// Parses the bytes of a `model.cfg` and returns its model configuration record.
///
/// # Errors
/// The bytes are not a readable model configuration.
pub fn model_config_from_bytes(bytes: &[u8]) -> Result<ModelConfigRecord, ScanError> {
    let m = ModelConfig::parse_bytes(bytes).map_err(|e| ScanError(e.to_string()))?;
    Ok(model_config_from_model(&m))
}

/// The record of an already parsed model configuration, copied field by field.
#[must_use]
pub fn model_config_from_model(m: &ModelConfig) -> ModelConfigRecord {
    ModelConfigRecord {
        tex_detail_factor: m.tex_detail_factor,
        ctc_schemes: m.ctc_schemes.iter().map(texture::ctc_scheme).collect(),
        ctc_textures: m.ctc_textures.iter().map(texture::ctc_texture).collect(),
        text_textures: m.text_textures.iter().map(texture::text_texture).collect(),
        script_textures: m
            .script_textures
            .iter()
            .map(texture::script_texture)
            .collect(),
        lods: m.lods.iter().map(mesh::lod).collect(),
        interior_lights: m.interior_lights.iter().map(lights::interior).collect(),
        spotlights: m.spotlights.iter().map(lights::spot).collect(),
        lights: m
            .lights
            .iter()
            .map(crate::scenery::light_from_sco)
            .collect(),
        smokes: m.smokes.iter().map(lights::smoke).collect(),
        warnings: m.warnings.clone(),
        unknown_fields: m.unknown_fields.clone(),
        texchanges: m.texchanges.clone(),
    }
}

/// The record of one `[newanim]` block of a parsed model, copied field by field (the scenery
/// meshes still hold the parser's animations until S4).
#[must_use]
pub fn anim_from_model(a: &ModelAnim) -> ModelAnimRecord {
    anim::anim(a)
}

/// The record of one `[mesh]` block of a parsed model, copied field by field.
#[must_use]
pub fn mesh_from_model(m: &ModelMesh) -> ModelMeshRecord {
    mesh::mesh(m)
}

/// The record of one level-of-detail group of a parsed model, copied field by field.
#[must_use]
pub fn lod_from_model(l: &ModelLod) -> ModelLodRecord {
    mesh::lod(l)
}
