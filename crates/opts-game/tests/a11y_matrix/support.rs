//! The screen list of the accessibility matrix, and the language and theme switches of a running
//! screen app (used by the contrast and the control checks only).

use bevy::prelude::*;
use opts_gui::l10n::Localization;
use opts_gui::theme::mode::ThemeKind;
use opts_gui::theme::AccentPreset;

use opts_game::app_state::AppState;
use opts_game::first_run::Step;

use crate::layout::preferences;
use crate::screens::setup::{build_with, Setup};
use crate::screens::{self, Screen as Shared};

/// A screen the matrix checks: the shared screens, and the two first-run steps, which only this
/// binary builds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Home,
    Help,
    Settings,
    Wizard,
    Pause,
    FirstRunChoose,
    Welcome,
    Summary,
}

impl Screen {
    pub const ALL: [Screen; 8] = [
        Screen::Home,
        Screen::Help,
        Screen::Settings,
        Screen::Wizard,
        Screen::Pause,
        Screen::FirstRunChoose,
        Screen::Welcome,
        Screen::Summary,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Screen::Home => "home",
            Screen::Help => "help",
            Screen::Settings => "settings",
            Screen::Wizard => "wizard",
            Screen::Pause => "pause",
            Screen::FirstRunChoose => "first-run-choose",
            Screen::Welcome => "welcome",
            Screen::Summary => "summary",
        }
    }
}

/// Builds `screen` at `w` x `h` with `kind` and `accent`: a shared screen through the shared
/// builder, a first-run step through the first-run state.
pub fn build(
    screen: Screen,
    w: u32,
    h: u32,
    kind: opts_gui::theme::mode::ThemeKind,
    accent: opts_gui::theme::AccentPreset,
) -> App {
    let shared = match screen {
        Screen::Home => Shared::Home,
        Screen::Help => Shared::Help,
        Screen::Settings => Shared::Settings,
        Screen::Wizard => Shared::Wizard,
        Screen::Pause => Shared::Pause,
        Screen::Summary => Shared::Summary,
        Screen::FirstRunChoose | Screen::Welcome => {
            let step = if screen == Screen::Welcome {
                Step::Welcome
            } else {
                Step::Choose
            };
            let setup = Setup {
                name: screen.name(),
                state: AppState::MainMenu,
                first_run: Some(step),
                summary: false,
                paused: false,
            };
            return build_with(setup, w, h, kind, accent);
        }
    };
    screens::build(shared, w, h, kind, accent)
}

/// Switches the language of a running app (`en`, `de`, `en-XA`).
pub fn set_locale(app: &mut App, locale: &str) {
    app.world_mut()
        .resource_mut::<Localization>()
        .set_locale(locale);
    for _ in 0..4 {
        app.update();
    }
}

/// Switches the theme of a running app.
pub fn set_theme(app: &mut App, kind: ThemeKind, accent: AccentPreset) {
    app.insert_resource(preferences(kind, accent));
    for _ in 0..4 {
        app.update();
    }
}
