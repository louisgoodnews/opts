//! The disabled look of a text button (OPTS-056, decision 0018). The label stays `Primary` in its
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
#[path = "disabled/tests/unit.rs"]
mod tests;
