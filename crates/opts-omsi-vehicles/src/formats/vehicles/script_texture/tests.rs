//! Unit tests for `super` (`script_texture.rs`).

use super::*;
use std::collections::HashMap;

#[test]
fn cpu_script_texture_draw_rect_and_pixel_sampling() {
    let mut canvas = CpuScriptTexture::new(64, 32);
    assert_eq!(canvas.width(), 64);
    assert_eq!(canvas.height(), 32);

    canvas.lock();
    assert!(canvas.is_locked());

    // Set color A=255, R=200, G=100, B=50
    canvas.set_color(255, 200, 100, 50);
    canvas.draw_rect(10, 5, 20, 15);

    // Sample inside rect
    canvas.read_pixel(15, 10);
    assert_eq!(canvas.get_r(), 200.0);
    assert_eq!(canvas.get_g(), 100.0);
    assert_eq!(canvas.get_b(), 50.0);
    assert_eq!(canvas.get_a(), 255.0);

    // Sample outside rect
    canvas.read_pixel(0, 0);
    assert_eq!(canvas.get_r(), 0.0);
    assert_eq!(canvas.get_g(), 0.0);

    // Sample out of bounds
    canvas.read_pixel(-1, 50);
    assert_eq!(canvas.get_r(), 0.0);

    canvas.unlock();
    assert!(!canvas.is_locked());
    assert!(canvas.is_dirty());
}

#[test]
fn st_filter_leaves_the_dots_sharp() {
    let mut canvas = CpuScriptTexture::new(8, 8);
    canvas.lock();
    canvas.set_color(255, 255, 160, 0);
    canvas.draw_rect(3, 3, 3, 3);
    canvas.unlock();
    let drawn = canvas.raw_rgba().to_vec();
    for _ in 0..3 {
        canvas.filter();
    }
    assert_eq!(canvas.raw_rgba(), &drawn[..]);
}

#[test]
fn cpu_script_texture_text_out() {
    let mut canvas = CpuScriptTexture::new(128, 32);
    let mut chars = HashMap::new();
    chars.insert(
        'A',
        GlyphCell {
            x_start: 0,
            x_end: 8,
            y_top: 0,
        },
    );
    chars.insert(
        'B',
        GlyphCell {
            x_start: 8,
            x_end: 16,
            y_top: 0,
        },
    );
    let glyphs = GlyphCells {
        chars: &chars,
        line_height: 12,
        gap: 1,
    };

    canvas.set_color(255, 255, 0, 0);
    canvas.text_out(5, 5, &glyphs, "AB", 0, 2);

    // Pen advances: 5 + 8 (A) + 2 (spacing) + 1 (gap) = 16
    // Character A should be drawn around (5..13, 5..17)
    canvas.read_pixel(6, 6);
    assert_eq!(canvas.get_r(), 255.0);
    assert_eq!(canvas.get_g(), 0.0);
}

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
