//! The control protocol's widget methods: `ui.tree`, `ui.click`, `ui.focus`, `ui.action` and
//! `ui.state`, and the scroll and text-input helpers of `ui_ext`. They drive `opts_gui` widgets,
//! so they live with the GUI and are registered by `opts-game`.

pub mod ui;
pub mod ui_ext;

use opts_bevy::control::state::ControlRegistry;

/// Registers the widget methods.
pub fn register(r: &mut ControlRegistry) {
    ui::register(r);
    ui_ext::register(r);
}
