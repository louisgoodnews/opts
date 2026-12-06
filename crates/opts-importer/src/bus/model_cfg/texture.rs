//! Texture declarations of a model configuration: text, script and colour-change textures.

use opts_model::model_cfg::{
    CtcSchemeRecord, CtcTextureRecord, ScriptTextureRecord, TextTextureRecord,
};
use opts_omsi::formats::vehicles::model::{CtcScheme, CtcTexture, ScriptTexture, TextTexture};

/// A text texture declaration.
pub(super) fn text_texture(t: &TextTexture) -> TextTextureRecord {
    TextTextureRecord {
        variable: t.variable.clone(),
        font_name: t.font_name.clone(),
        width: t.width,
        height: t.height,
        full_color: t.full_color,
        color_rgb: t.color_rgb,
        orientation: t.orientation,
        grid: t.grid,
    }
}

/// A script texture declaration.
pub(super) fn script_texture(t: &ScriptTexture) -> ScriptTextureRecord {
    ScriptTextureRecord {
        width: t.width,
        height: t.height,
    }
}

/// A colour-change scheme.
pub(super) fn ctc_scheme(s: &CtcScheme) -> CtcSchemeRecord {
    CtcSchemeRecord {
        name: s.name.clone(),
        texture_path: s.texture_path.clone(),
        default_index: s.default_index,
    }
}

/// A colour-change texture mapping.
pub(super) fn ctc_texture(t: &CtcTexture) -> CtcTextureRecord {
    CtcTextureRecord {
        name: t.name.clone(),
        texture_path: t.texture_path.clone(),
    }
}
