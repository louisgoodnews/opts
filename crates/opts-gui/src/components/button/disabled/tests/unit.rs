//! Unit tests of `opts-gui/src/components/button/disabled.rs`.

use super::*;
use crate::theme::accent::AccentPreset;

fn scheme(kind: ThemeKind) -> ColorScheme {
    ColorScheme::for_kind(kind, AccentPreset::TransitBlue.color())
}

#[test]
fn disabled_text_label_meets_the_text_minimum_on_every_theme() {
    for kind in [ThemeKind::Light, ThemeKind::Dark, ThemeKind::HighContrast] {
        let scheme = scheme(kind);
        let surface = scheme.get(ColorRole::Surface);
        let disabled = text_label_color(&scheme, kind, true);
        let ratio = contrast_ratio(disabled, surface);
        let min = text_min(kind);
        assert!(
            ratio >= min,
            "{kind:?}: the disabled Reset label is {ratio:.2}:1 on the surface, needs {min}:1"
        );
        assert_ne!(
            disabled,
            text_label_color(&scheme, kind, false),
            "{kind:?}: still reads as disabled"
        );
    }
}

/// A disabled Reset must read as disabled by a measured contrast step (decision 0018), not only
/// by a colour inequality: the disabled label keeps the text minimum and sits clearly below
/// the enabled label.
#[test]
fn disabled_text_label_steps_down_from_the_enabled_label() {
    for kind in [ThemeKind::Light, ThemeKind::Dark, ThemeKind::HighContrast] {
        let scheme = scheme(kind);
        let surface = scheme.get(ColorRole::Surface);
        let enabled = contrast_ratio(text_label_color(&scheme, kind, false), surface);
        let disabled = contrast_ratio(text_label_color(&scheme, kind, true), surface);
        let min = text_min(kind);
        assert!(
            disabled >= min,
            "{kind:?}: disabled label {disabled:.2}:1, needs {min}:1"
        );
        assert!(
            enabled >= disabled * 1.25,
            "{kind:?}: enabled {enabled:.2}:1 vs disabled {disabled:.2}:1, the step must be at least 1.25x"
        );
    }
}

#[test]
fn only_non_text_buttons_keep_the_scrim_over_a_disabled_control() {
    assert!(!scrim_drawn(Some(ButtonVariant::Text), true));
    assert!(scrim_drawn(Some(ButtonVariant::Filled), true));
    assert!(scrim_drawn(None, true));
    assert!(!scrim_drawn(None, false));
}
