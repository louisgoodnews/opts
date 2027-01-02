//! System turning activations of buttons into click events and callbacks.

use bevy::prelude::*;

use super::disabled::text_label_color;
use super::{Button, ButtonVariant, M3Button, OnClickCallback};
use crate::interaction::{activation::Activated, events::ButtonClicked, state::Disabled};
use crate::theme::MaterialTheme;
use crate::tokens::components::ForegroundRole;

/// System turning [`Activated`] on every [`Button`] (M3 or hand-built) into [`ButtonClicked`]
/// events and callbacks.
pub fn button_click_system(
    mut commands: Commands,
    mut activated: MessageReader<Activated>,
    buttons: Query<Option<&OnClickCallback>, (With<Button>, Without<Disabled>)>,
    mut click_events: MessageWriter<ButtonClicked>,
) {
    for Activated(entity) in activated.read() {
        if let Ok(callback) = buttons.get(*entity) {
            click_events.write(ButtonClicked(*entity));
            if let Some(cb) = callback {
                (cb.0)(&mut commands, *entity);
            }
        }
    }
}

/// Draws the label of a disabled text button in its disabled colour (OPTS-056, decision 0018): a
/// disabled Reset keeps the text minimum at the lowest contrast that meets it. An enabled label is
/// left to its own colour (a selected entry draws on a filled background); a label that was dimmed
/// and is enabled again goes back to its role colour. Runs after the foreground sync.
pub fn sync_text_button_labels(
    theme: Res<MaterialTheme>,
    buttons: Query<(&M3Button, Has<Disabled>, &Children)>,
    mut labels: Query<(&ForegroundRole, &mut TextColor)>,
) {
    let dimmed = text_label_color(&theme.scheme, theme.scheme.kind, true);
    for (m3, disabled, children) in &buttons {
        if m3.variant != ButtonVariant::Text {
            continue;
        }
        for child in children.iter() {
            let Ok((role, mut text)) = labels.get_mut(child) else {
                continue;
            };
            let color = if disabled {
                dimmed
            } else if text.0 == dimmed {
                theme.scheme.get(role.0)
            } else {
                continue;
            };
            if text.0 != color {
                text.0 = color;
            }
        }
    }
}
