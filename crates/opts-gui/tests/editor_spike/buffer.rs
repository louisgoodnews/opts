//! The 500-line buffer and the widget bundle shared by the tests and the desktop example.

use bevy::prelude::*;
use bevy::text::{EditableText, LineBreak, TextLayout};
use bevy::ui_widgets::TextInput;

/// Number of lines in the spike buffer.
pub const LINES: usize = 500;

/// A 500-line script-like buffer; line `n` starts with `line n` (1-based, three digits).
pub fn buffer() -> String {
    (1..=LINES)
        .map(|n| format!("line {n:03} let speed = read(\"v\") + {n};"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A multi-line, non-wrapping editor of fixed size.
pub fn editor(text: &str) -> impl Bundle {
    let mut input = EditableText::default();
    input.editor_mut().set_text(text);
    input.allow_newlines = true;
    input.visible_lines = None;
    (
        Node {
            width: Val::Px(600.0),
            height: Val::Px(400.0),
            ..default()
        },
        TextInput,
        input,
        TextLayout {
            linebreak: LineBreak::NoWrap,
            ..default()
        },
        TextFont {
            font_size: 14.0.into(),
            ..default()
        },
    )
}
