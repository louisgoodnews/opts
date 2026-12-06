//! The vehicle model configuration (`model.cfg`) as plain records (M-0177 S3a).
//!
//! The records copy the values of the OMSI parser field by field; no OMSI type is named here.
//! `opts-importer` fills them with `model_config_from_bytes`, which takes the bytes of the file
//! the caller has read: a bus manifest only names its `model.cfg`, so the record never reads it.

use std::collections::BTreeMap;

mod anim;
mod light;
mod material;
mod mesh;
mod smoke;
mod texture;
mod viewpoint;

pub use anim::{AnimActionRecord, ModelAnimRecord};
pub use light::{InteriorLightRecord, LightEffectRecord, SpotlightRecord};
pub use material::{
    BumpMapRecord, EnvMapRecord, FreeTexRecord, LightMapRecord, ModelMaterialRecord,
    TextureChangeRecord,
};
pub use mesh::{MeshBoneRecord, MeshVisibilityRecord, ModelLodRecord, ModelMeshRecord};
pub use smoke::SmokeRecord;
pub use texture::{CtcSchemeRecord, CtcTextureRecord, ScriptTextureRecord, TextTextureRecord};
pub use viewpoint::ViewpointFlags;

/// The root of a vehicle model configuration (`model.cfg`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelConfigRecord {
    /// Global texture detail factor (`[tex_detail_factor]`), when set.
    pub tex_detail_factor: Option<f32>,
    /// Colour-change schemes (`[ctc]`).
    pub ctc_schemes: Vec<CtcSchemeRecord>,
    /// Colour-change texture mappings (`[ctctexture]`).
    pub ctc_textures: Vec<CtcTextureRecord>,
    /// Text textures (`[texttexture]`, `[texttexture_enh]`).
    pub text_textures: Vec<TextTextureRecord>,
    /// Script textures (`[scripttexture]`).
    pub script_textures: Vec<ScriptTextureRecord>,
    /// Level-of-detail groups, in file order.
    pub lods: Vec<ModelLodRecord>,
    /// Interior lights outside any mesh.
    pub interior_lights: Vec<InteriorLightRecord>,
    /// Spotlights outside any mesh.
    pub spotlights: Vec<SpotlightRecord>,
    /// Light effects (`[light_enh]`, `[light_enh_2]`) in declaration order. Opaque: see
    /// [`LightEffectRecord`]; M-0177 S4 replaces it with the native scenery light type.
    pub lights: Vec<LightEffectRecord>,
    /// Particle emitters (`[smoke]`) in declaration order.
    pub smokes: Vec<SmokeRecord>,
    /// Blocks that were not understood (malformed light effects), with the reason.
    pub warnings: Vec<String>,
    /// Global keywords that were not understood.
    pub unknown_fields: BTreeMap<String, Vec<Vec<String>>>,
    /// Texchange files (`[texchanges]`), as written.
    pub texchanges: Vec<String>,
}

impl ModelConfigRecord {
    /// The meshes drawn at close range: the implicit group before the first `[LOD]` together with
    /// the first explicit group, as the parser's `detail_lod` gives them.
    #[must_use]
    pub fn detail_lod(&self) -> Option<ModelLodRecord> {
        let first = self.lods.first()?;
        match self.lods.get(1) {
            Some(second) if first.threshold <= 0.0 && second.threshold > 0.0 => {
                let mut merged = second.clone();
                merged.meshes.splice(0..0, first.meshes.iter().cloned());
                Some(merged)
            }
            _ => Some(first.clone()),
        }
    }

    /// The number of meshes over all LOD groups.
    #[must_use]
    pub fn total_mesh_count(&self) -> usize {
        self.lods.iter().map(|lod| lod.meshes.len()).sum()
    }
}
