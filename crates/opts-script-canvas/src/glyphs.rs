//! The neutral glyph-cell input of [`ScriptTextureCanvas::text_out`](super::ScriptTextureCanvas::text_out):
//! the cells of a bitmap font, without the file format's types. The caller copies a font's
//! cells into it, so the canvas does not depend on the OFT parser or on the records.

use std::collections::HashMap;

/// One glyph cell of a font bitmap: the columns of the glyph and its top row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlyphCell {
    /// First pixel column of the glyph.
    pub x_start: u32,
    /// Column after the glyph, including the spacing to the next one.
    pub x_end: u32,
    /// Top pixel row of the glyph cell.
    pub y_top: u32,
}

/// The glyph cells of one font for drawing: the cells by character, the cell height and the
/// horizontal gap between glyphs.
#[derive(Debug, Clone, Copy)]
pub struct GlyphCells<'a> {
    /// Glyph cells by character.
    pub chars: &'a HashMap<char, GlyphCell>,
    /// Glyph cell height in pixels, including vertical spacing.
    pub line_height: u32,
    /// Extra horizontal pixels between glyphs.
    pub gap: u32,
}
