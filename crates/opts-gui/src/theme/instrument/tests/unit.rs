//! Unit tests of `opts-gui/src/theme/instrument.rs`.

use super::*;
use crate::theme::contrast::{composite_over, contrast_ratio};

fn readable_over(palette: &InstrumentPalette, backdrop: Color) -> Vec<(&'static str, f32)> {
    let panel = composite_over(palette.panel, backdrop);
    [
        ("text", palette.text, 4.5),
        ("text_dim", palette.text_dim, 4.5),
        ("ok", palette.ok, 3.0),
        ("warning", palette.warning, 3.0),
        ("alarm", palette.alarm, 3.0),
        ("needle", palette.needle, 3.0),
    ]
    .into_iter()
    .map(|(n, c, min)| (n, contrast_ratio(c, panel) / min))
    .collect()
}

#[test]
fn every_instrument_colour_is_readable_over_a_bright_and_a_dark_scene() {
    let tokens = InstrumentTokens::default();
    for variant in [InstrumentVariant::Day, InstrumentVariant::Night] {
        for backdrop in [Color::WHITE, Color::BLACK, Color::srgb(0.5, 0.7, 1.0)] {
            for (name, ratio_over_min) in readable_over(tokens.palette(variant), backdrop) {
                assert!(
                    ratio_over_min >= 1.0,
                    "{variant:?} {name} over {backdrop:?}: {ratio_over_min:.2}x of the minimum"
                );
            }
        }
    }
}

#[test]
fn night_is_dimmer_than_day() {
    let t = InstrumentTokens::default();
    let lum = |c: Color| crate::theme::contrast::relative_luminance(c);
    assert!(lum(t.night.text) < lum(t.day.text));
}
