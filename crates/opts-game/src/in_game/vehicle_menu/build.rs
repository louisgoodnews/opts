//! Builders of the menu pages.

use super::*;

pub(super) fn label(
    p: &mut ChildSpawnerCommands,
    text: impl Into<String>,
    size: f32,
    role: ColorRole,
) {
    p.spawn((
        Text::new(text.into()),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        ForegroundRole(role),
    ));
}

pub(super) fn button(
    p: &mut ChildSpawnerCommands,
    text: &str,
    selected: bool,
    action: Action,
) -> Entity {
    let e = button_builder(text, selected).spawn_child(p);
    p.commands().entity(e).insert(action);
    e
}

/// A row of a name list: like [`button`], but a name wider than the row breaks inside the word
/// (the list is as wide as its longest name only up to its maximum), so it is never cut off.
pub(super) fn name_button(
    p: &mut ChildSpawnerCommands,
    text: &str,
    selected: bool,
    action: Action,
) -> Entity {
    let e = button_builder(text, selected)
        .wrap_anywhere()
        .spawn_child(p);
    p.commands().entity(e).insert(action);
    e
}

fn button_builder(text: &str, selected: bool) -> ButtonBuilder {
    if selected {
        ButtonBuilder::filled(text)
    } else {
        ButtonBuilder::tonal(text)
    }
}

pub(super) fn scroll_list(
    p: &mut ChildSpawnerCommands,
    which: usize,
    offset: f32,
    height: Val,
    fill: impl FnOnce(&mut ChildSpawnerCommands),
) {
    p.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            width: Val::Percent(100.0),
            // Rows take the list's width, so a long name wraps inside the list.
            align_items: AlignItems::Stretch,
            height,
            flex_grow: 1.0,
            min_height: Val::Px(0.0),
            overflow: Overflow::scroll_y(),
            padding: UiRect::right(Val::Px(6.0)),
            ..default()
        },
        ScrollPosition(Vec2::new(0.0, offset)),
        ListScroll(which),
    ))
    .with_children(fill);
}

pub(super) fn build_main(
    commands: &mut Commands,
    _theme: &MaterialTheme,
    status: &str,
    rows: &[(RowSig, String)],
) {
    let (root, content) = ModalBuilder::new()
        .with_size_percent(40.0, 60.0)
        .with_width_range(420.0, 640.0)
        .spawn(commands);
    commands.entity(root).insert(MenuRoot);
    commands.entity(content).with_children(|p| {
        label(p, "Vehicle", 22.0, ColorRole::Primary);
        label(p, status, 13.0, ColorRole::OnSurfaceVariant);
        for ((id, active, _), text) in rows {
            p.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(6.0),
                width: Val::Percent(100.0),
                ..default()
            })
            .with_children(|row| {
                let switch = button(row, text, *active, Action::Switch(*id));
                row.commands()
                    .entity(switch)
                    .insert(UiId::new(format!("vehicle.session.{id}.switch")));
                let reset = button(row, "Reset on road", false, Action::ResetOnRoad(*id));
                row.commands()
                    .entity(reset)
                    .insert(UiId::new(format!("vehicle.session.{id}.reset")));
                let respawn = button(row, "Respawn", false, Action::Respawn(*id));
                row.commands()
                    .entity(respawn)
                    .insert(UiId::new(format!("vehicle.session.{id}.respawn")));
                let despawn = button(row, "Despawn", false, Action::DespawnId(*id));
                row.commands()
                    .entity(despawn)
                    .insert(UiId::new(format!("vehicle.session.{id}.despawn")));
            });
        }
        button(p, "Spawn vehicle…", true, Action::OpenSelect);
        let jump = button(p, "Jump to entry point…", false, Action::OpenJump);
        p.commands().entity(jump).insert(UiId::new("vehicle.jump"));
        let change = button(p, "Change map…", false, Action::OpenChangeMap);
        p.commands()
            .entity(change)
            .insert(UiId::new("vehicle.change_map"));
        let setvars = button(p, "Setvars…", false, Action::OpenSetvars);
        p.commands()
            .entity(setvars)
            .insert(UiId::new("vehicle.setvars"));
        let configs = button(p, "Configurations…", false, Action::OpenConfigs);
        p.commands()
            .entity(configs)
            .insert(UiId::new("vehicle.configs"));
        let route = button(p, "Line and destination…", false, Action::OpenRoute);
        p.commands()
            .entity(route)
            .insert(UiId::new("vehicle.route"));
        button(p, "Close", false, Action::Close);
    });
}
pub(super) use super::select_page::build_select;

mod columns;
pub(super) use columns::{column, fitting_column, growing_column};

mod config;
pub(super) use config::{build_config, respawn_marker};
mod rows;
pub(super) use rows::setvar_rows;
