//! Golden output of `text_out` through the parser's font: the parser's cells, copied into the
//! neutral glyph input, draw the bytes the parser-typed `text_out` drew before S13 step B.

use std::collections::HashMap;

use super::*;

/// FNV-1a over the canvas bytes.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// A two-glyph font in the `.oft` layout, parsed by the parser (the golden test's input).
const GOLDEN_OFT: &str = "[newfont]\r\nGolden\r\ng.bmp\r\ng_a.bmp\r\n12\r\n1\r\n[char]\r\nA\r\n0\r\n8\r\n0\r\n[char]\r\nB\r\n8\r\n16\r\n0\r\n";

/// Golden value of `text_out` for [`GOLDEN_OFT`], "AB A" at (5, 5), spacing 2, taken from the
/// parser-typed output before the neutral glyph input existed (S13 step B).
const GOLDEN_TEXT_OUT: u64 = 6_865_719_504_252_139_237;

#[test]
fn text_out_golden_output_is_unchanged() {
    let file = crate::formats::oft::OftFile::parse(GOLDEN_OFT.as_bytes()).expect("parse");
    let font = &file.fonts[0];
    // The neutral input: the parser's cells copied into the glyph type, field by field.
    let chars: HashMap<char, GlyphCell> = font
        .chars
        .iter()
        .map(|(c, g)| {
            (
                *c,
                GlyphCell {
                    x_start: g.x_start,
                    x_end: g.x_end,
                    y_top: g.y_top,
                },
            )
        })
        .collect();
    let glyphs = GlyphCells {
        chars: &chars,
        line_height: font.line_height,
        gap: font.gap,
    };
    let mut canvas = CpuScriptTexture::new(128, 32);
    canvas.set_color(255, 255, 0, 0);
    canvas.text_out(5, 5, &glyphs, "AB A", 0, 2);
    assert_eq!(fnv1a(canvas.raw_rgba()), GOLDEN_TEXT_OUT);
}
