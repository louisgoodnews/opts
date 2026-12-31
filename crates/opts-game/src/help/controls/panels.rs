//! The camera and map groups of the controls table.

use bevy::prelude::KeyCode;

use super::table::{
    bind, rebindable, CAMERA, DOOR_CAMERA, FULLMAP, LANE_OVERLAY, MINIMAP, VIRTUAL_MIRRORS,
};
use super::Group;
use crate::shell::keys;

pub(super) const CAMERA_GROUP: Group = (
    keys::HELP_GROUP_CAMERA,
    &[
        rebindable(
            &[
                "camera_ego",
                "camera_cockpit",
                "camera_external",
                "camera_passenger",
                "camera_free",
            ],
            "1 / 2 / 3 / 4 / 5",
            &[
                KeyCode::Digit1,
                KeyCode::Digit2,
                KeyCode::Digit3,
                KeyCode::Digit4,
                KeyCode::Digit5,
            ],
            keys::HELP_KEY_CAMERA,
            CAMERA,
        ),
        rebindable(
            &["camera_previous"],
            "0",
            &[KeyCode::Digit0],
            keys::HELP_KEY_CAMERA_PREV,
            CAMERA,
        ),
        rebindable(
            &["camera_reset"],
            "Shift+Space",
            &[KeyCode::Space],
            keys::HELP_KEY_CAMERA_RESET,
            CAMERA,
        ),
        rebindable(
            &["camera_view_prev", "camera_view_next"],
            "PageUp / PageDown",
            &[KeyCode::PageUp, KeyCode::PageDown],
            keys::HELP_KEY_CAMERA_VIEW,
            CAMERA,
        ),
        bind(
            "Tab",
            &[KeyCode::Tab],
            keys::HELP_KEY_VIRTUAL_MIRRORS,
            VIRTUAL_MIRRORS,
        ),
    ],
);

pub(super) const MAP_GROUP: Group = (
    keys::HELP_GROUP_MAP,
    &[
        rebindable(
            &["minimap_toggle", "minimap_rotate", "minimap_speed_zoom"],
            "F7 / Shift+F7 / Ctrl+F7",
            &[KeyCode::F7],
            keys::HELP_KEY_MINIMAP,
            MINIMAP,
        ),
        rebindable(
            &["minimap_zoom_in", "minimap_zoom_out"],
            "+ / -",
            &[KeyCode::Equal, KeyCode::Minus],
            keys::HELP_KEY_MINIMAP_ZOOM,
            MINIMAP,
        ),
        rebindable(
            &["full_map"],
            "F6",
            &[KeyCode::F6],
            keys::HELP_KEY_FULLMAP,
            FULLMAP,
        ),
        bind(
            "Esc",
            &[KeyCode::Escape],
            keys::HELP_KEY_FULLMAP_ESC,
            FULLMAP,
        ),
        bind(
            "F11 / Shift+F11",
            &[KeyCode::F11],
            keys::HELP_KEY_LANES,
            LANE_OVERLAY,
        ),
        rebindable(
            &["door_camera"],
            "F4",
            &[KeyCode::F4],
            keys::HELP_KEY_DOOR_CAMERA,
            DOOR_CAMERA,
        ),
    ],
);
