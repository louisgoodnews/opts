//! Material Design 3 DateSelect widget for picking dates.

use crate::interaction::events::DateSelected;
use bevy::prelude::*;

use crate::{theme::color::ColorRole, tokens::components::ForegroundRole};

/// Marker component for an M3 date selector.
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct M3DateSelect {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl Default for M3DateSelect {
    fn default() -> Self {
        Self {
            year: 2026,
            month: 10,
            day: 8,
        }
    }
}

/// Builder for constructing a DateSelect widget.
#[derive(Debug, Clone)]
pub struct DateSelectBuilder {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl DateSelectBuilder {
    /// Creates a new date selector with the given initial date.
    pub fn new(year: i32, month: u32, day: u32) -> Self {
        Self {
            year,
            month: month.clamp(1, 12),
            day: day.clamp(1, 31),
        }
    }

    /// Spawns the date selector container and its child controls.
    pub fn spawn(self, commands: &mut Commands) -> Entity {
        let root = commands
            .spawn((
                (Node {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(8.0),
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(8.0)),
                    ..default()
                }),
                M3DateSelect {
                    year: self.year,
                    month: self.month,
                    day: self.day,
                },
            ))
            .id();

        let formatted_date = format!("{:04}-{:02}-{:02}", self.year, self.month, self.day);
        commands.entity(root).with_children(|parent| {
            parent.spawn((
                Text::new(formatted_date),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor::default(),
                ForegroundRole(ColorRole::OnSurface),
            ));
        });

        root
    }

    /// Spawns the date selector as a child inside a parent [`ChildSpawnerCommands`].
    pub fn spawn_child(self, parent: &mut ChildSpawnerCommands) -> Entity {
        let formatted_date = format!("{:04}-{:02}-{:02}", self.year, self.month, self.day);
        let mut root_cmd = parent.spawn((
            (Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(8.0),
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(8.0)),
                ..default()
            }),
            M3DateSelect {
                year: self.year,
                month: self.month,
                day: self.day,
            },
        ));

        let root = root_cmd.id();

        root_cmd.with_children(|child_parent| {
            child_parent.spawn((
                Text::new(formatted_date),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor::default(),
                ForegroundRole(ColorRole::OnSurface),
            ));
        });

        root
    }
}

/// System that detects changes in [`M3DateSelect`] entities and emits [`DateSelected`].
pub fn date_select_system(
    query: Query<(Entity, &M3DateSelect), Changed<M3DateSelect>>,
    mut events: MessageWriter<DateSelected>,
) {
    for (entity, date) in &query {
        events.write(DateSelected {
            entity,
            year: date.year,
            month: date.month,
            day: date.day,
        });
    }
}

#[cfg(test)]
#[path = "date_select/tests/unit.rs"]
mod tests;
