//! Bridges from the records back to the parser's types, for the callers that still take the
//! parser type (the script texture canvas until S13 step B removes the last one). The copy is
//! lossless: every field of the parser type is set from the record.

use opts_model::{OftFile, OftFont};
use opts_omsi::formats::oft as parser;

/// The parser's font rebuilt from its record.
#[must_use]
pub fn oft_font_to_parsed(f: &OftFont) -> parser::OftFont {
    parser::OftFont {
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
                    parser::OftChar {
                        x_start: g.x_start,
                        x_end: g.x_end,
                        y_top: g.y_top,
                    },
                )
            })
            .collect(),
    }
}

/// The parser's file rebuilt from its record.
#[must_use]
pub fn oft_file_to_parsed(f: &OftFile) -> parser::OftFile {
    parser::OftFile {
        fonts: f.fonts.iter().map(oft_font_to_parsed).collect(),
    }
}
