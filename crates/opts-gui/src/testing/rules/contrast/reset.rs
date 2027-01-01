//! Contrast of the disabled labels of Reset buttons (OPTS-056, decision 0018).
//!
//! A disabled text button is skipped by the enabled-text check, so its label is measured here
//! instead: the colour it is drawn in (its `TextColor`, already blended by `text_label_color`)
//! with the disabled scrim laid over it when one is drawn, against the colour behind it.

use super::*;
use crate::interaction::layer::StateLayerLink;

/// The disabled control of `entity` whose id ends in `/reset`, when `entity` is one of its labels.
fn disabled_reset_of(world: &World, entity: Entity) -> Option<Entity> {
    let mut cur = Some(entity);
    while let Some(e) = cur {
        let is_reset = world
            .get::<UiId>(e)
            .is_some_and(|u| u.0.ends_with("/reset"));
        if is_reset && world.get::<Disabled>(e).is_some() {
            return Some(e);
        }
        cur = world.get::<ChildOf>(e).map(|c| c.parent());
    }
    None
}

/// The colour the disabled scrim of `button` lays over its content (transparent when none).
fn scrim_of(world: &World, button: Entity) -> Color {
    world
        .get::<StateLayerLink>(button)
        .and_then(|link| world.get::<BackgroundColor>(link.scrim))
        .map_or(Color::NONE, |bg| bg.0)
}

/// Measures every visible disabled Reset label against `text_min` (4.5:1, 7:1 in high contrast)
/// and records each label that falls below it.
pub(super) fn check_disabled_reset_labels(
    world: &mut World,
    root: Color,
    text_min: f32,
    report: &mut ContrastReport,
) {
    let mut q = world.query::<(Entity, &Text, &TextColor)>();
    let labels: Vec<(Entity, String, Color)> = q
        .iter(world)
        .filter(|(_, t, _)| !t.0.trim().is_empty())
        .map(|(e, t, c)| (e, t.0.clone(), c.0))
        .collect();
    for (e, text, fg) in labels {
        let Some(button) = disabled_reset_of(world, e) else {
            continue;
        };
        if hidden(world, e) {
            continue;
        }
        let Some(bg) = resolved_background(world, e, root, true) else {
            report.over_image += 1;
            continue;
        };
        let mut drawn = composite_over(fg, bg);
        let scrim = scrim_of(world, button);
        if scrim.alpha() > 0.0 {
            drawn = composite_over(scrim, drawn);
        }
        let ratio = contrast_ratio(drawn, bg);
        report.checked += 1;
        if ratio + 1e-3 < text_min {
            let id = world
                .get::<UiId>(button)
                .map_or(format!("{button:?}"), |u| u.0.to_string());
            report.violations.push(format!(
                "disabled reset label {text:?} of {id} is {ratio:.2}:1, needs {text_min} ({} on {})",
                crate::theme::contrast::to_hex(drawn),
                crate::theme::contrast::to_hex(bg)
            ));
        }
    }
}
