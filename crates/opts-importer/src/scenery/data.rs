//! The data records of a scenery object (M-0177 S9e2): tree, bounding box, attachment points,
//! text textures and the change-the-colour picker, copied field by field from the parser.

use opts_model::{AttachmentRecord, BoundingBoxRecord, CtcRecord, TextTextureRecord, TreeRecord};
use opts_omsi::formats::scenery::sco::{
    ScoAttachment, ScoBoundingBox, ScoCtc, ScoTextTexture, ScoTree,
};

/// The billboard tree definition, copied field by field.
#[must_use]
pub fn tree_from_sco(t: &ScoTree) -> TreeRecord {
    TreeRecord {
        texture: t.texture.clone(),
        min_height: t.min_height,
        max_height: t.max_height,
        min_width_ratio: t.min_width_ratio,
        max_width_ratio: t.max_width_ratio,
    }
}

/// The bounding box, copied field by field.
#[must_use]
pub fn bounding_box_from_sco(b: &ScoBoundingBox) -> BoundingBoxRecord {
    BoundingBoxRecord {
        half_extents: b.half_extents.to_array(),
        center: b.center.to_array(),
    }
}

/// One attachment point, copied field by field.
#[must_use]
pub fn attachment_from_sco(a: &ScoAttachment) -> AttachmentRecord {
    AttachmentRecord {
        translation: a.translation.to_array(),
        rotation_deg: a.rotation_deg.to_array(),
    }
}

/// One text texture definition, copied field by field.
#[must_use]
pub fn text_texture_from_sco(t: &ScoTextTexture) -> TextTextureRecord {
    TextTextureRecord {
        string_index: t.string_index,
        string_var: t.string_var.clone(),
        font_name: t.font_name.clone(),
        width: t.width,
        height: t.height,
        color_mode: t.color_mode,
        text_color: t.text_color,
        orientation: t.orientation,
    }
}

/// The change-the-colour picker, copied field by field.
#[must_use]
pub fn ctc_from_sco(c: &ScoCtc) -> CtcRecord {
    CtcRecord {
        var_name: c.var_name.clone(),
        texture_dir: c.texture_dir.clone(),
        default_index: c.default_index,
    }
}
