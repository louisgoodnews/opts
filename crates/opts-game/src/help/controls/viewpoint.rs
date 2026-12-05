//! The viewpoint editor group of the controls table: the keys of the driver's view editor.

use bevy::prelude::KeyCode;

use super::table::{rebindable, VIEWPOINT};
use super::Group;
use crate::shell::keys;

pub(super) const VIEWPOINT_GROUP: Group = (
    keys::HELP_GROUP_VIEWPOINT,
    &[
        rebindable(
            &["viewpoint_open"],
            "Shift+Tab",
            &[KeyCode::Tab],
            keys::HELP_KEY_VIEWPOINT,
            VIEWPOINT,
        ),
        rebindable(
            &["viewpoint_save"],
            "Enter",
            &[KeyCode::Enter],
            keys::HELP_KEY_VIEWPOINT,
            VIEWPOINT,
        ),
        rebindable(
            &["viewpoint_scope"],
            "Ctrl+M",
            &[KeyCode::KeyM],
            keys::HELP_KEY_VIEWPOINT,
            VIEWPOINT,
        ),
        rebindable(
            &["viewpoint_reset"],
            "Home",
            &[KeyCode::Home],
            keys::HELP_KEY_VIEWPOINT,
            VIEWPOINT,
        ),
    ],
);
