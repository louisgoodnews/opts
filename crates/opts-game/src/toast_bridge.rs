//! Shows the toasts that `opts-bevy` requests as [`ToastRequest`] messages. The text comes from
//! the localization table, with the English text of the request as the fallback.

use bevy::prelude::*;
use opts_bevy::toast_request::ToastRequest;
use opts_gui::components::toast::ToastBuilder;
use opts_gui::l10n::Localization;

/// z-index of a toast drawn above the report dialog.
const ABOVE_MODAL_Z: i32 = 2000;

/// Spawns a toast for each request read this frame.
pub fn show_toast_requests(
    mut commands: Commands,
    mut requests: MessageReader<ToastRequest>,
    loc: Option<Res<Localization>>,
) {
    for request in requests.read() {
        let text = loc
            .as_deref()
            .and_then(|l| l.format(request.key.0, &[]))
            .unwrap_or_else(|| request.key.1.to_owned());
        let toast = ToastBuilder::new(text)
            .with_duration(request.duration_secs)
            .spawn(&mut commands);
        if request.above_modal {
            commands.entity(toast).insert(GlobalZIndex(ABOVE_MODAL_Z));
        }
    }
}
