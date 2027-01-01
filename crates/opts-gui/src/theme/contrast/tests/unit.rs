//! Unit tests of `opts-gui/src/theme/contrast.rs`.

use super::*;

#[test]
fn black_on_white_is_21() {
    assert!((contrast_ratio(Color::BLACK, Color::WHITE) - 21.0).abs() < 0.01);
    assert!((contrast_ratio(Color::WHITE, Color::WHITE) - 1.0).abs() < 1e-4);
}

#[test]
fn ensure_contrast_reaches_the_minimum_in_both_directions() {
    let dark = Color::srgb(0.07, 0.07, 0.09);
    let light = Color::srgb(0.99, 0.97, 0.99);
    let mid = Color::srgb(0.5, 0.5, 0.5);
    let lifted = ensure_contrast(mid, &[dark], 4.5, true);
    assert!(contrast_ratio(lifted, dark) >= 4.5);
    let sunk = ensure_contrast(mid, &[light], 4.5, false);
    assert!(contrast_ratio(sunk, light) >= 4.5);
}

#[test]
fn ensure_contrast_leaves_passing_colours_alone() {
    assert_eq!(
        ensure_contrast(Color::WHITE, &[Color::BLACK], 7.0, true),
        Color::WHITE
    );
}

#[test]
fn composite_blends_by_alpha() {
    let c = composite_over(Color::srgba(1.0, 1.0, 1.0, 0.5), Color::BLACK).to_srgba();
    assert!((c.red - 0.5).abs() < 1e-4);
}

#[test]
fn hex_roundtrip() {
    let c = parse_hex("#0061A4").expect("valid");
    assert_eq!(to_hex(c), "#0061A4");
    assert!(parse_hex("#12345").is_none());
    assert!(parse_hex("zzzzzz").is_none());
}
