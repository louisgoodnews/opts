//! Headless app with real UI layout and Bevy's `TextInputPlugin`, driven by key messages.

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::ButtonState;
use bevy::input_focus::{InputDispatchPlugin, InputFocus};
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui_widgets::TextInputPlugin;
use bevy::window::PrimaryWindow;
use opts_gui::testing::layout_base;

use crate::buffer::{buffer, editor};

/// Builds the app, spawns the focused 500-line editor and settles the layout.
pub fn spike() -> (App, Entity) {
    let mut app = layout_base();
    if !app.is_plugin_added::<InputDispatchPlugin>() {
        app.add_plugins(InputDispatchPlugin);
    }
    if !app.is_plugin_added::<TextInputPlugin>() {
        app.add_plugins(TextInputPlugin);
    }
    app.update();
    let entity = app.world_mut().spawn(editor(&buffer())).id();
    app.update();
    app.insert_resource(InputFocus::from_entity(entity));
    app.update();
    (app, entity)
}

/// The widget state.
pub fn input(app: &App, entity: Entity) -> &EditableText {
    app.world()
        .get::<EditableText>(entity)
        .expect("editor entity")
}

/// Caret position as a byte offset.
pub fn caret(app: &App, entity: Entity) -> usize {
    input(app, entity).editor().raw_selection().focus().index()
}

fn send(app: &mut App, key_code: KeyCode, key: Key, state: ButtonState, text: Option<&str>) {
    let window = app
        .world_mut()
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .single(app.world())
        .expect("primary window");
    app.world_mut().write_message(KeyboardInput {
        key_code,
        logical_key: key,
        state,
        text: text.map(Into::into),
        repeat: false,
        window,
    });
}

/// Presses and releases `key` while holding `modifiers`, then runs the frames that apply it.
pub fn chord(app: &mut App, modifiers: &[(KeyCode, Key)], key: Key, text: Option<&str>) {
    for (code, modifier) in modifiers {
        send(app, *code, modifier.clone(), ButtonState::Pressed, None);
    }
    send(app, KeyCode::F24, key.clone(), ButtonState::Pressed, text);
    app.update();
    send(app, KeyCode::F24, key, ButtonState::Released, None);
    for (code, modifier) in modifiers {
        send(app, *code, modifier.clone(), ButtonState::Released, None);
    }
    app.update();
}

/// A key without modifiers.
pub fn key(app: &mut App, key: Key) {
    chord(app, &[], key, None);
}

/// Control, as a modifier for [`chord`].
pub const CTRL: (KeyCode, Key) = (KeyCode::ControlLeft, Key::Control);
/// Shift, as a modifier for [`chord`].
pub const SHIFT: (KeyCode, Key) = (KeyCode::ShiftLeft, Key::Shift);
