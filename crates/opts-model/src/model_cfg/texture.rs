//! Script-driven textures of a vehicle model: text textures, script textures and colour-change
//! (CTC) schemes and textures.

/// A text texture declaration (`texttexture`, `texttexture_enh`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextTextureRecord {
    /// Script variable holding the text.
    pub variable: String,
    /// Font name.
    pub font_name: String,
    /// Texture width in pixels.
    pub width: u32,
    /// Texture height in pixels.
    pub height: u32,
    /// Whether the texture is full colour.
    pub full_color: bool,
    /// Text colour in RGB (0-255).
    pub color_rgb: [u8; 3],
    /// Orientation (`texttexture_enh` only).
    pub orientation: Option<u32>,
    /// Grid setting (`texttexture_enh` only).
    pub grid: Option<u32>,
}

/// A script texture declaration (`scripttexture`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptTextureRecord {
    /// Texture width in pixels.
    pub width: u32,
    /// Texture height in pixels.
    pub height: u32,
}

/// A colour-change scheme (`ctc`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CtcSchemeRecord {
    /// Scheme name.
    pub name: String,
    /// Texture path.
    pub texture_path: String,
    /// Default index; `0` when the file omits it.
    pub default_index: i32,
}

/// A colour-change texture mapping (`ctctexture`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CtcTextureRecord {
    /// Name the mapping is known by.
    pub name: String,
    /// Texture path.
    pub texture_path: String,
}
