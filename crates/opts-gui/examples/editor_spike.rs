//! OPTS-225 spike, desktop half: a 500-line editor on Bevy's `EditableText` for the checklist in
//! `docs/dev/research/opts-scripting/225-editor-spike.md`. Not part of the game.
//!
//! `cargo run -p opts-gui --example editor_spike`; add `--features bevy/system_clipboard` to
//! check copy and paste against other programs.

use bevy::input_focus::{AutoFocus, InputFocusPlugin};
use bevy::prelude::*;

#[path = "../tests/editor_spike/buffer.rs"]
mod buffer;
#[path = "../tests/editor_spike/wheel.rs"]
mod wheel;

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((
        buffer::editor(&buffer::buffer()),
        bevy::text::TextCursorStyle::default(),
        AutoFocus,
    ));
}

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    if !app.is_plugin_added::<InputFocusPlugin>() {
        app.add_plugins(InputFocusPlugin);
    }
    app.add_observer(wheel::scroll_on_wheel)
        .add_systems(Startup, setup)
        .run();
}
