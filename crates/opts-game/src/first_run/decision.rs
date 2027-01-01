//! First-run decisions as pure functions: what to do with the installation found at start-up, and
//! how to judge the folder a user picked.

use std::path::PathBuf;

use crate::omsi_root::root_from_selection;

/// What the start-up check knows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StartupFacts {
    /// `--omsi-path`, or the root above `--map-path`.
    pub explicit: Option<PathBuf>,
    /// `$OMSI_PATH`.
    pub env: Option<PathBuf>,
    /// The folder the user confirmed earlier (settings), if it is still an installation.
    pub saved: Option<PathBuf>,
    /// The installation Steam's library configuration names ([`crate::steam_library`]).
    pub steam: Option<PathBuf>,
    /// Whether a window is there to ask in (not `--headless`, not `--autostart`).
    pub interactive: bool,
}

/// What start-up does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartupDecision {
    /// Use this folder. `remember` says whether it is saved to the settings.
    Adopt {
        /// The installation root.
        root: PathBuf,
        /// Save it (a folder the user did not give explicitly and that is not saved yet).
        remember: bool,
    },
    /// Ask the user to choose a folder.
    Choose,
    /// Nothing found and nobody to ask (headless): the catalogue stays empty.
    Missing,
}

/// The decision for `facts`: an explicit choice (command line, environment, saved) is used as it
/// is; an installation found through Steam is used and remembered without asking (project lead,
/// 2026-10-25; `docs/src/roadmap/phase-9/flow.md` section 3.1). Only when Steam does not know it
/// is the user asked to choose a folder.
pub fn decide(facts: &StartupFacts) -> StartupDecision {
    if let Some(root) = facts.explicit.clone().or_else(|| facts.env.clone()) {
        return StartupDecision::Adopt {
            root,
            remember: false,
        };
    }
    if let Some(root) = facts.saved.clone() {
        return StartupDecision::Adopt {
            root,
            remember: false,
        };
    }
    match (&facts.steam, facts.interactive) {
        (Some(root), _) => StartupDecision::Adopt {
            root: root.clone(),
            remember: true,
        },
        (None, true) => StartupDecision::Choose,
        (None, false) => StartupDecision::Missing,
    }
}

/// Why a picked folder was not accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChooseError {
    /// The dialog was closed without a folder.
    Cancelled,
    /// The folder is not an installation: it needs `maps` and `Vehicles`.
    NotInstallation(PathBuf),
}

/// Judges the dialog's answer: the installation root (a picked `maps/Grundorf` resolves to the
/// installation above it) or the reason it is not one.
pub fn check_choice(answer: Option<PathBuf>) -> Result<PathBuf, ChooseError> {
    let picked = answer.ok_or(ChooseError::Cancelled)?;
    root_from_selection(&picked).ok_or(ChooseError::NotInstallation(picked))
}

/// Whether the welcome screen is due: the content is read, there is no history and it was never
/// shown. An upgrade with history never sees it.
pub fn welcome_due(welcome_done: bool, has_history: bool, content_ready: bool) -> bool {
    !welcome_done && !has_history && content_ready
}

#[cfg(test)]
#[path = "decision/tests/unit.rs"]
mod tests;
