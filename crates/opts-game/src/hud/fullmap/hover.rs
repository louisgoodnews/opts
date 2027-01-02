//! The hover of the full-size map (OPTS-128 stage 4): the scheduled bus under the cursor shows its
//! line, destination and course in a label beside the cursor. Only scheduled buses are picked;
//! the mini map has no hover.

mod pick;
#[cfg(test)]
#[path = "hover/tests/unit.rs"]
mod tests;
mod text;

use bevy::ecs::system::SystemParam;

use super::overlay::FullMapRoot;
use super::*;
use crate::hud::route_path::ScheduledVehicles;

pub use pick::nearest_bus;
pub use text::{bus_label, BusWords};

/// The label: a panel beside the cursor, a child of the overlay so it goes with the map.
#[derive(Component, Debug, Clone, Copy)]
pub struct FullMapHover;

/// The label's text.
#[derive(Component, Debug, Clone, Copy)]
pub struct FullMapHoverText;

/// Distance of the label's corner from the cursor (logical px).
const OFFSET_PX: f32 = 16.0;

/// The label text and the cursor for the bus under the cursor, if any.
fn hovered_label(
    state: &FullMapState,
    scheduled: &ScheduledVehicles,
    loc: &Localization,
    cursor: Option<Vec2>,
) -> Option<(Vec2, String)> {
    let cursor = cursor?;
    let i = nearest_bus(&scheduled.buses, &state.viewport, state.screen, cursor)?;
    let line = loc.t(keys::FULLMAP_BUS_LINE);
    let destination = loc.t(keys::FULLMAP_BUS_DESTINATION);
    let course = loc.t(keys::FULLMAP_BUS_COURSE);
    let words = BusWords {
        line: &line,
        destination: &destination,
        course: &course,
    };
    Some((cursor, bus_label(&scheduled.buses[i], &words)))
}

/// Spawns the label under the overlay root, with its text and position.
fn spawn_label(
    root: &mut ChildSpawnerCommands,
    palette: &InstrumentPalette,
    cursor: Vec2,
    text: &str,
) {
    root.spawn((
        panel(
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(cursor.x + OFFSET_PX),
                top: Val::Px(cursor.y + OFFSET_PX),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            RadiusLevel::Medium,
            palette,
        ),
        Pickable::IGNORE,
        FullMapHover,
    ))
    .with_children(|p| {
        p.spawn((
            texts(text, TypeScale::Label, InstrumentInk::Text, palette),
            FullMapHoverText,
        ));
    });
}

/// What the hover reads: the map, the scheduled buses, the texts and the look.
#[derive(SystemParam)]
pub struct HoverEnv<'w, 's> {
    /// The map's state (open, view, the window size).
    pub state: Res<'w, FullMapState>,
    /// The scheduled buses with their records.
    pub scheduled: Res<'w, ScheduledVehicles>,
    /// The texts of the label's fields.
    pub loc: Res<'w, Localization>,
    /// The theme, once there.
    pub theme: Option<Res<'w, MaterialTheme>>,
    /// The instrument variant.
    pub variant: Res<'w, InstrumentVariant>,
    /// The primary window (the cursor).
    pub windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
}

/// The label's entities: the overlay root it hangs from and the label itself.
#[derive(SystemParam)]
pub struct HoverNodes<'w, 's> {
    /// The overlay's root.
    pub roots: Query<'w, 's, Entity, With<FullMapRoot>>,
    /// The label entities.
    pub hovers: Query<'w, 's, Entity, With<FullMapHover>>,
    /// The label's position.
    pub nodes: Query<'w, 's, &'static mut Node, With<FullMapHover>>,
    /// The label's text.
    pub texts: Query<'w, 's, &'static mut Text, With<FullMapHoverText>>,
}

/// Shows the label of the scheduled bus under the cursor, moves it with the cursor, and removes it
/// when no bus is under the cursor or the map is shut.
pub fn hover(mut commands: Commands, env: HoverEnv, mut nodes: HoverNodes) {
    let cursor = env.windows.single().ok().and_then(Window::cursor_position);
    let found = if env.state.open {
        hovered_label(&env.state, &env.scheduled, &env.loc, cursor)
    } else {
        None
    };
    let Some((cursor, text)) = found else {
        for e in &nodes.hovers {
            commands.entity(e).despawn();
        }
        return;
    };
    if nodes.hovers.is_empty() {
        let Some(root) = nodes.roots.iter().next() else {
            return;
        };
        let palette = *env
            .theme
            .as_ref()
            .map_or(&opts_gui::theme::InstrumentTokens::default().day, |t| {
                t.instrument(*env.variant)
            });
        commands
            .entity(root)
            .with_children(|r| spawn_label(r, &palette, cursor, &text));
        return;
    }
    let (left, top) = (Val::Px(cursor.x + OFFSET_PX), Val::Px(cursor.y + OFFSET_PX));
    for mut node in &mut nodes.nodes {
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
    }
    for mut t in &mut nodes.texts {
        if t.0 != text {
            t.0.clone_from(&text);
        }
    }
}
