//! The menus group of the controls table: the pause menu, the simulation pause, the vehicle menu,
//! the help, the developer panel and the session's keys.

use bevy::prelude::KeyCode;

use super::table::{
    bind, rebindable, DEV, EGO, HELP, PAUSE, QUICK_SAVE, SESSION, SIM_PAUSE, THEME, ZONE_OVERLAY,
};
use super::Group;
use crate::shell::keys;

pub(super) const MENUS_GROUP: Group = (
    keys::HELP_GROUP_MENUS,
    &[
        bind("Esc", &[KeyCode::Escape], keys::HELP_KEY_PAUSE_MENU, PAUSE),
        rebindable(
            &["pause"],
            "P",
            &[KeyCode::KeyP],
            keys::HELP_KEY_SIM_PAUSE,
            SIM_PAUSE,
        ),
        bind("Alt", &[KeyCode::AltLeft], keys::HELP_KEY_VEHICLE_MENU, EGO),
        rebindable(
            &["switch_vehicle", "switch_vehicle_prev"],
            "F8 / Shift+F8",
            &[KeyCode::F8],
            keys::HELP_KEY_SWITCH_VEHICLE,
            SESSION,
        ),
        rebindable(
            &["quick_save"],
            "F5",
            &[KeyCode::F5],
            keys::HELP_KEY_QUICK_SAVE,
            QUICK_SAVE,
        ),
        rebindable(
            &["quick_load"],
            "F9",
            &[KeyCode::F9],
            keys::HELP_KEY_QUICK_LOAD,
            QUICK_SAVE,
        ),
        rebindable(&["help"], "F1", &[KeyCode::F1], keys::HELP_KEY_HELP, HELP),
        rebindable(
            &["theme"],
            "F2",
            &[KeyCode::F2],
            keys::HELP_KEY_THEME,
            THEME,
        ),
        rebindable(
            &["developer_panel", "developer_panel_detail"],
            "F10 / Shift+F10",
            &[KeyCode::F10],
            keys::HELP_KEY_DEV,
            DEV,
        ),
        rebindable(
            &["spatial_zone_overlay"],
            "Shift+F12",
            &[KeyCode::F12],
            keys::HELP_KEY_ZONES,
            ZONE_OVERLAY,
        ),
    ],
);
