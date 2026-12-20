//! Requests for a toast. `opts-bevy` has no widgets: a system that wants a toast writes a
//! [`ToastRequest`], and the UI layer (`opts-game`) shows it, localised from the key.

use bevy::prelude::*;

/// A toast to show: the localization key with its English text, and how long it stays.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct ToastRequest {
    /// Localization key `(id, English text)`; the English text is the fallback.
    pub key: (&'static str, &'static str),
    /// Seconds on screen.
    pub duration_secs: f32,
    /// Drawn above the report dialog, so a failure stays visible while the dialog is open.
    pub above_modal: bool,
}
