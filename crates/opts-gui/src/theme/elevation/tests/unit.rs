//! Unit tests of `opts-gui/src/theme/elevation.rs`.

use super::*;
use crate::theme::contrast::contrast_ratio;

#[test]
fn level_zero_is_flat_and_the_rest_cast_a_shadow() {
    let s = ColorScheme::dark();
    assert!(ElevationLevel::Level0.shadow(&s).is_none());
    for l in [
        ElevationLevel::Level1,
        ElevationLevel::Level2,
        ElevationLevel::Level3,
        ElevationLevel::Level4,
        ElevationLevel::Level5,
    ] {
        assert!(l.shadow(&s).is_some(), "{l:?}");
    }
}

#[test]
fn tint_applies_in_both_themes_and_keeps_text_readable() {
    for s in [ColorScheme::dark(), ColorScheme::light()] {
        for l in [ElevationLevel::Level1, ElevationLevel::Level5] {
            let tinted = l.tinted(&s, ColorRole::SurfaceContainerHigh);
            assert_ne!(tinted, s.get(ColorRole::SurfaceContainerHigh));
            assert!(
                contrast_ratio(tinted, s.get(ColorRole::OnSurface)) >= 4.5,
                "{l:?} {:?}",
                s.kind
            );
        }
    }
}

#[test]
fn dark_shadows_are_denser() {
    let alpha = |s: &ColorScheme| {
        ElevationLevel::Level3
            .shadow(s)
            .and_then(|b| b.0.first().map(|st| st.color.alpha()))
            .unwrap_or(0.0)
    };
    assert!(alpha(&ColorScheme::dark()) > alpha(&ColorScheme::light()));
}
