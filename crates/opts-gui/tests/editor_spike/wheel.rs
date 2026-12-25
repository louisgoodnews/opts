//! Mouse-wheel scrolling: `TextInputPlugin` handles none, so the editor adds this observer.

use bevy::picking::events::PointerScroll;
use bevy::prelude::*;
use bevy::text::{EditableText, TextEdit};

/// Scrolls a text input by the wheel's lines. Pixel deltas are not converted here.
pub fn scroll_on_wheel(scroll: On<PointerScroll>, mut inputs: Query<&mut EditableText>) {
    if let Ok(mut input) = inputs.get_mut(scroll.entity) {
        input.queue_edit(TextEdit::ScrollByLines(-scroll.y));
    }
}
