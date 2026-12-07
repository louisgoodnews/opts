//! Bitmap fonts (`Fonts/*.oft`) as native records: the glyph cells of each font, copied field by
//! field from the parser by `opts-importer`.

use std::collections::HashMap;

/// One glyph cell in the font bitmaps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OftChar {
    /// First pixel column of the glyph.
    pub x_start: u32,
    /// Column after the glyph, including the spacing to the next one.
    pub x_end: u32,
    /// Top pixel row of the glyph cell.
    pub y_top: u32,
}

/// A bitmap font.
#[derive(Debug, Clone, PartialEq)]
pub struct OftFont {
    /// Registry name used by `[texttexture]` (compared case-insensitively).
    pub name: String,
    /// Colour bitmap file name (relative to the `.oft`).
    pub bitmap: String,
    /// Alpha bitmap file name.
    pub alpha: String,
    /// Glyph cell height in pixels, including vertical spacing.
    pub line_height: u32,
    /// Extra horizontal pixels between glyphs.
    pub gap: u32,
    /// Glyph cells by character.
    pub chars: HashMap<char, OftChar>,
}

/// A parsed `.oft` file: its fonts in file order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OftFile {
    /// Fonts in file order.
    pub fonts: Vec<OftFont>,
}
