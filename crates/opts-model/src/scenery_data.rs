//! The data records of a scenery object: billboard tree, bounding box, attachment points, text
//! textures and the change-the-colour picker (M-0177 S9e2). Plain values, copied field by field
//! from the parser's `ScoTree`, `ScoBoundingBox`, `ScoAttachment`, `ScoTextTexture` and `ScoCtc`.

/// Billboard tree (`[tree]`): the texture and the default height and width-ratio ranges.
#[derive(Debug, Clone, PartialEq)]
pub struct TreeRecord {
    /// Billboard texture file.
    pub texture: String,
    /// Minimum height in metres.
    pub min_height: f32,
    /// Maximum height in metres.
    pub max_height: f32,
    /// Minimum width/height ratio.
    pub min_width_ratio: f32,
    /// Maximum width/height ratio.
    pub max_width_ratio: f32,
}

/// Bounding box of a scenery object, in object-local metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingBoxRecord {
    /// Half extents along the local X, Y and Z axes.
    pub half_extents: [f32; 3],
    /// Centre offset along the local X, Y and Z axes.
    pub center: [f32; 3],
}

/// An attachment point (`[new_attachment]`): where objects placed with `[attachObj]` sit on this
/// object, in file order.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AttachmentRecord {
    /// Position in the object's frame (x right, y forward, z up), metres.
    pub translation: [f32; 3],
    /// Rotation about x, y and z in degrees (z: about the up axis).
    pub rotation_deg: [f32; 3],
}

/// Text texture render definition (`[texttexture]`, `[texttexture_enh]`).
#[derive(Debug, Clone, PartialEq)]
pub struct TextTextureRecord {
    /// Source string variable index (`0` when the source is named, see `string_var`).
    pub string_index: usize,
    /// Source string variable name (`[texttexture_enh]` addresses its string by name).
    pub string_var: Option<String>,
    /// Font name.
    pub font_name: String,
    /// Rendered texture width in pixels.
    pub width: u32,
    /// Rendered texture height in pixels.
    pub height: u32,
    /// Colour mode (0 = monochrome, 1 = keep colours).
    pub color_mode: u32,
    /// Text colour, RGB 0..255.
    pub text_color: [u8; 3],
    /// Alignment: 0 centred, 1 left, 2 right.
    pub orientation: u32,
}

/// Change-the-colour (CTC) repaint picker: the variable that receives the selection, the livery
/// folder and the default selection index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CtcRecord {
    /// Variable name that receives the selection.
    pub var_name: String,
    /// Relative folder with the livery textures.
    pub texture_dir: String,
    /// Default selection index.
    pub default_index: usize,
}
