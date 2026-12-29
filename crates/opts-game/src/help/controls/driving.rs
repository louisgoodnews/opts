//! The driving and rail groups of the controls table.

use bevy::prelude::KeyCode;

use super::table::{rebindable, CAB_SWITCH, RAIL_CONTROLS, RAIL_TRACK, SIM};
use super::Group;
use crate::shell::keys;

pub(super) const DRIVING_GROUP: Group = (
    keys::HELP_GROUP_DRIVING,
    &[
        rebindable(
            &["throttle", "throttle_alt", "brake", "brake_alt"],
            "W / S / ↑ / ↓",
            &[
                KeyCode::KeyW,
                KeyCode::KeyS,
                KeyCode::ArrowUp,
                KeyCode::ArrowDown,
            ],
            keys::HELP_KEY_THROTTLE,
            SIM,
        ),
        rebindable(
            &["steer_left", "steer_right"],
            "← / →",
            &[KeyCode::ArrowLeft, KeyCode::ArrowRight],
            keys::HELP_KEY_STEER,
            SIM,
        ),
        rebindable(
            &["parking_brake"],
            ".",
            &[KeyCode::Period],
            keys::HELP_KEY_PARKING,
            SIM,
        ),
        rebindable(
            &["refuel"],
            "F12",
            &[KeyCode::F12],
            keys::HELP_KEY_REFUEL,
            SIM,
        ),
        rebindable(
            &["tempomat"],
            "K",
            &[KeyCode::KeyK],
            keys::HELP_KEY_TEMPOMAT,
            SIM,
        ),
        rebindable(
            &["lane_assist"],
            "I",
            &[KeyCode::KeyI],
            keys::HELP_KEY_LANE_ASSIST,
            SIM,
        ),
        rebindable(
            &["gear_drive", "gear_neutral", "gear_reverse"],
            "D / N / R",
            &[KeyCode::KeyD, KeyCode::KeyN, KeyCode::KeyR],
            keys::HELP_KEY_GEARS,
            SIM,
        ),
    ],
);

pub(super) const RAIL_GROUP: Group = (
    keys::HELP_GROUP_RAIL,
    &[
        rebindable(
            &["rail_forward", "rail_reverse"],
            "W / S",
            &[KeyCode::KeyW, KeyCode::KeyS],
            keys::HELP_KEY_RAIL_DIRECTION,
            RAIL_CONTROLS,
        ),
        rebindable(
            &["rail_lever_up", "rail_lever_down"],
            "Q / Y",
            &[KeyCode::KeyQ, KeyCode::KeyZ],
            keys::HELP_KEY_RAIL_LEVER,
            RAIL_CONTROLS,
        ),
        rebindable(
            &["rail_lever_zero"],
            "X",
            &[KeyCode::KeyX],
            keys::HELP_KEY_RAIL_ZERO,
            RAIL_CONTROLS,
        ),
        rebindable(
            &["rail_switch_toggle"],
            "G",
            &[KeyCode::KeyG],
            keys::HELP_KEY_RAIL_SWITCH,
            RAIL_TRACK,
        ),
        rebindable(
            &["rail_switch_cab"],
            "F3",
            &[KeyCode::F3],
            keys::HELP_KEY_RAIL_CAB,
            CAB_SWITCH,
        ),
        rebindable(
            &[
                "rail_branch_left",
                "rail_branch_straight",
                "rail_branch_right",
            ],
            "← ↑ →",
            &[KeyCode::ArrowLeft, KeyCode::ArrowUp, KeyCode::ArrowRight],
            keys::HELP_KEY_TRAM,
            RAIL_TRACK,
        ),
    ],
);
