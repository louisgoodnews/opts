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

/// Keeps the label of every text button in its state colour (OPTS-056, decision 0018): a disabled
/// Reset draws its label at the lowest text contrast that still meets the minimum, so it reads as
/// disabled. Runs after the foreground sync, so the state colour is set every frame.
pub fn sync_text_button_labels(
    theme: Res<MaterialTheme>,
    buttons: Query<(&M3Button, Has<Disabled>, &Children)>,
    mut labels: Query<&mut TextColor, With<ForegroundRole>>,
) {
    let kind = theme.scheme.kind;
    for (m3, disabled, children) in &buttons {
        if m3.variant != ButtonVariant::Text {
            continue;
        }
        let color = text_label_color(&theme.scheme, kind, disabled);
        for child in children.iter() {
            if let Ok(mut text) = labels.get_mut(child) {
                if text.0 != color {
                    text.0 = color;
                }
            }
        }
    }
}
