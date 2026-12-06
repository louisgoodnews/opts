//! Material modifiers of a mesh: the texture slots and their maps, alpha and texture changes.

/// Environment map of a material (`matl_envmap`).
#[derive(Debug, Clone, PartialEq)]
pub struct EnvMapRecord {
    /// Texture file name.
    pub texture: String,
    /// Strength factor.
    pub factor: f32,
}

/// Light map of a material (`matl_lightmap`).
#[derive(Debug, Clone, PartialEq)]
pub struct LightMapRecord {
    /// Texture file name.
    pub texture: String,
    /// Script variable driving the light map.
    pub variable: String,
}

/// Bump map of a material (`matl_bumpmap`).
#[derive(Debug, Clone, PartialEq)]
pub struct BumpMapRecord {
    /// Texture file name.
    pub texture: String,
    /// Strength factor.
    pub factor: f32,
}

/// Free texture of a material (`matl_freetex`).
#[derive(Debug, Clone, PartialEq)]
pub struct FreeTexRecord {
    /// Texture file name.
    pub texture: String,
    /// Script variable selecting the texture.
    pub variable: String,
}

/// A colour-change texture entry of a material (`matl_change`).
#[derive(Debug, Clone, PartialEq)]
pub struct TextureChangeRecord {
    /// Texture file name.
    pub texture: String,
    /// Index of the change.
    pub index: u32,
    /// Script variable driving the change (empty when none).
    pub variable: String,
}

/// One material of a mesh (`matl`, with its modifier blocks).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelMaterialRecord {
    /// Base texture file name.
    pub texture: String,
    /// Material slot index.
    pub slot_index: u32,
    /// Alpha mode (`matl_alpha`), when set.
    pub alpha_mode: Option<u32>,
    /// Script variable scaling the alpha (`alphascale`).
    pub alpha_scale_var: Option<String>,
    /// Script variable moving the texture in Y (`texcoordtransy`).
    pub tex_coord_trans_y_var: Option<String>,
    /// Environment map, when set.
    pub env_map: Option<EnvMapRecord>,
    /// Environment map mask texture, when set.
    pub env_map_mask: Option<String>,
    /// Light map, when set.
    pub light_map: Option<LightMapRecord>,
    /// Night map texture, when set.
    pub night_map: Option<String>,
    /// Bump map, when set.
    pub bump_map: Option<BumpMapRecord>,
    /// Transparency map texture, when set.
    pub trans_map: Option<String>,
    /// Index of the text texture the material uses (`usetexttexture`), when set.
    pub text_texture_index: Option<usize>,
    /// Index of the script texture the material uses (`usescripttexture` or a `\S:` map), when set.
    pub script_texture_index: Option<usize>,
    /// Free texture, when set.
    pub free_tex: Option<FreeTexRecord>,
    /// Colour-change entries, in file order.
    pub texture_changes: Vec<TextureChangeRecord>,
    /// Whether depth writing is off (`matl_nozwrite`).
    pub no_z_write: bool,
    /// Whether the depth test is off (`matl_nozcheck`).
    pub no_z_check: bool,
    /// Whether the texture addressing is clamped (`matl_texadress_clamp`).
    pub clamp_addressing: bool,
    /// Modifiers that were not understood, kept as written.
    pub unknown_modifiers: Vec<(String, Vec<String>)>,
}
