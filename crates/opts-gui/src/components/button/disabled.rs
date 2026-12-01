//! The disabled look of a text button (ISS-056, decision 0018). The label stays `Primary` in its
//! role, but a disabled text label is drawn as `Primary` blended toward the surface by the largest
//! amount that still meets the theme's text minimum: it reads as disabled by a measured contrast
//! step, and never falls below the text minimum. The disabled scrim is not drawn over a text button,
//! because it would pull the label below the minimum on the light theme. Other buttons keep the scrim.

use bevy::color::{Alpha, Color};

use super::ButtonVariant;
use crate::theme::accent::text_min;
use crate::theme::color::{ColorRole, ColorScheme};
use crate::theme::contrast::{composite_over, contrast_ratio};
use crate::theme::mode::ThemeKind;

/// The colour of a text button's label: `Primary` when enabled; when disabled, `Primary` blended
/// toward the surface until its contrast is as low as possible while still meeting the text minimum.
pub fn text_label_color(scheme: &ColorScheme, kind: ThemeKind, disabled: bool) -> Color {
    let label = scheme.get(ColorRole::Primary);
    if !disabled {
        return label;
    }
    let surface = scheme.get(ColorRole::Surface);
    let min = text_min(kind);
    if contrast_ratio(label, surface) < min {
        return label;
    }
    let blend = |t: f32| composite_over(surface.with_alpha(t), label);
    let (mut keeps, mut fails) = (0.0_f32, 1.0_f32);
    for _ in 0..24 {
        let mid = (keeps + fails) / 2.0;
        if contrast_ratio(blend(mid), surface) >= min {
            keeps = mid;
        } else {
            fails = mid;
        }
    }
    blend(keeps)
}

/// Whether the disabled scrim is drawn over a control of `variant` (`None`: not a button).
pub fn scrim_drawn(variant: Option<ButtonVariant>, disabled: bool) -> bool {
    disabled && variant != Some(ButtonVariant::Text)
}

#[cfg(test)]
mod tests {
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
}
