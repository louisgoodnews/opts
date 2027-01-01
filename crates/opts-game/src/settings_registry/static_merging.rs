//! The static merging setting (`graphics.static_merging`, OPTS-183): bakes the static scenery of a
//! tile into few meshes. Off by default; it applies at the next map load.

use super::descriptor::{Apply, Category, SettingDescriptor, SettingKind};
use crate::settings::GameSettings;

/// The static merging setting.
pub const STATIC_MERGING_KEY: &str = "graphics.static_merging";

/// Whether the settings ask for static merging (off when missing or not `true`).
#[must_use]
pub fn static_merging_of(settings: &GameSettings) -> bool {
    settings.raw(STATIC_MERGING_KEY).as_deref() == Some("true")
}

/// The static merging row of the graphics page.
pub(super) fn descriptor() -> SettingDescriptor {
    SettingDescriptor::new(
        STATIC_MERGING_KEY,
        SettingKind::Bool,
        "false",
        Category::Graphics,
        66,
        "set-static-merging",
        "set-static-merging-desc",
    )
    .keywords(&["merge", "batching", "instancing", "performance", "scenery"])
    .apply(Apply::NextLoad)
    .since("0.5")
}
