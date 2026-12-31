//! The columns of the menu pages: fixed, content-sized and growing widths.

use super::*;

pub(in crate::in_game::vehicle_menu) fn column(
    p: &mut ChildSpawnerCommands,
    width_percent: f32,
) -> Entity {
    p.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(8.0),
        width: Val::Percent(width_percent),
        height: Val::Percent(100.0),
        min_height: Val::Px(0.0),
        ..default()
    })
    .id()
}

/// A column as wide as its content: at least `min_px`, at most `max_percent` of its row. Names
/// longer than the maximum wrap inside it (see [`scroll_list`]).
pub(in crate::in_game::vehicle_menu) fn fitting_column(
    p: &mut ChildSpawnerCommands,
    min_px: f32,
    max_percent: f32,
) -> Entity {
    p.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(8.0),
        width: Val::Auto,
        min_width: Val::Px(min_px),
        max_width: Val::Percent(max_percent),
        flex_shrink: 0.0,
        height: Val::Percent(100.0),
        min_height: Val::Px(0.0),
        ..default()
    })
    .id()
}

/// A column of `width_percent` that takes the row's free space left over by the others.
pub(in crate::in_game::vehicle_menu) fn growing_column(
    p: &mut ChildSpawnerCommands,
    width_percent: f32,
) -> Entity {
    p.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(8.0),
        width: Val::Percent(width_percent),
        flex_grow: 1.0,
        height: Val::Percent(100.0),
        min_height: Val::Px(0.0),
        ..default()
    })
    .id()
}
