//! Bitmap fonts (`Fonts/*.oft`): the parser's `OftFile` and `OftFont` copied field by field into
//! the records of `opts-model` (R3: the values come from the parser, never re-derived).
//! [`bridge`] goes the other way for the callers that still take the parser type.

use opts_model::{OftChar, OftFile, OftFont};
use opts_omsi::formats::oft as parser;

use crate::ScanError;

mod bridge;

pub use bridge::{oft_file_to_parsed, oft_font_to_parsed};

/// Parses a `.oft` with the parser and copies the result.
///
/// # Errors
/// A `[newfont]` block is incomplete or has a non-numeric height or gap (the parser's message).
pub fn oft_from_bytes(bytes: &[u8]) -> Result<OftFile, ScanError> {
    parser::OftFile::parse(bytes)
        .map(|f| oft_from_parsed(&f))
        .map_err(ScanError)
}

/// The record of a parsed font file, copied field by field.
#[must_use]
pub fn oft_from_parsed(f: &parser::OftFile) -> OftFile {
    OftFile {
        fonts: f.fonts.iter().map(oft_font_from_parsed).collect(),
    }
}

/// The record of one parsed font, copied field by field.
#[must_use]
pub fn oft_font_from_parsed(f: &parser::OftFont) -> OftFont {
    OftFont {
        name: f.name.clone(),
        bitmap: f.bitmap.clone(),
        alpha: f.alpha.clone(),
        line_height: f.line_height,
        gap: f.gap,
        chars: f
            .chars
            .iter()
            .map(|(c, g)| {
                (
                    *c,
                    OftChar {
                        x_start: g.x_start,
                        x_end: g.x_end,
                        y_top: g.y_top,
                    },
                )
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests;
