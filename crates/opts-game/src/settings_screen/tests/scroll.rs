//! The settings pane scrolls with the mouse wheel when the page is laid out in a window of the
//! size the player reported (1920 x 1080), at 100 % and 200 % UI scale: on the Settings screen
//! and in the *Pause -> Settings* overlay.

use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::input::touch::TouchPhase;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy::ui::UiScale;
use bevy::window::PrimaryWindow;
use opts_gui::testing::layout_app;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::{temp_db, FakeDisplay, Log, NoFacts};
use crate::content_facts::ContentFactsStore;
use crate::settings::GameSettings;
use crate::settings_registry::display::DisplayBackend;
use crate::settings_registry::SettingsRegistryPlugin;
use crate::settings_screen::open_settings_overlay;
use crate::settings_screen::page::{spawn_settings_page, PagePane, SettingsPagePlugin};

/// A layout app of 1920 x 1080 physical pixels at `ui_scale`, with the settings resources.
fn window_app(name: &str, ui_scale: f32) -> App {
    let mut app = layout_app();
    let mut windows = app.world_mut().query::<&mut Window>();
    for mut window in windows.iter_mut(app.world_mut()) {
        window.resolution.set(1920.0, 1080.0);
    }
    let mut settings = GameSettings::default();
    settings.db_path_override = Some(temp_db(name));
    let log: Log = Arc::new(Mutex::new(Vec::new()));
    app.insert_resource(UiScale(ui_scale))
        .insert_resource(ContentFactsStore::new(Arc::new(NoFacts)))
        .insert_resource(settings)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(1)))
        .init_resource::<opts_bevy::head_track::HeadTrackSettings>()
        .insert_resource(DisplayBackend(Box::new(FakeDisplay(log))))
        .add_plugins((SettingsRegistryPlugin, SettingsPagePlugin));
    app
}

/// The Graphics page in a full-window root, as the no-shell Settings screen lays it out. The root
/// has logical pixel sizes (the window divided by the UI scale) because the test layout does not
/// size percentage roots from the window.
pub(super) fn settings_screen_app(name: &str, ui_scale: f32) -> App {
    let mut app = window_app(name, ui_scale);
    let root = app
        .world_mut()
        .spawn(Node {
            width: Val::Px(1920.0 / ui_scale),
            height: Val::Px(1080.0 / ui_scale),
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .id();
    {
        let mut commands = app.world_mut().commands();
        spawn_settings_page(&mut commands, root, Some("graphics"));
    }
    for _ in 0..6 {
        app.update();
    }
    app
}

/// The *Pause -> Settings* overlay, opened as the pause menu opens it.
pub(super) fn settings_overlay_app(name: &str, ui_scale: f32) -> App {
    let mut app = window_app(name, ui_scale);
    {
        let mut commands = app.world_mut().commands();
        open_settings_overlay(&mut commands);
    }
    app.update();
    // The test layout has no viewport, so a 100 % root would be 0 px: give the overlay root the
    // window's logical size, as the game's viewport does.
    let mut roots = app
        .world_mut()
        .query_filtered::<&mut Node, With<crate::settings_screen::SettingsOverlay>>();
    for mut node in roots.iter_mut(app.world_mut()) {
        node.width = Val::Px(1920.0 / ui_scale);
        node.height = Val::Px(1080.0 / ui_scale);
    }
    for _ in 0..6 {
        app.update();
    }
    app
}

/// The pane's entity, size, content size and centre, in physical pixels.
pub(super) fn pane_metrics(app: &mut App) -> (Entity, Vec2, Vec2, Vec2) {
    let mut q = app
        .world_mut()
        .query_filtered::<(Entity, &ComputedNode, &bevy::ui::UiGlobalTransform), With<PagePane>>();
    let (entity, node, transform) = q.single(app.world()).expect("one page pane");
    (
        entity,
        node.size(),
        node.content_size(),
        transform.translation,
    )
}

/// Moves the cursor over `at`, sends `lines` of wheel and returns the pane's scroll position.
pub(super) fn wheel_over(app: &mut App, pane: Entity, at: Vec2, lines: f32) -> f32 {
    let window_entity = {
        let mut q = app
            .world_mut()
            .query_filtered::<(Entity, &mut Window), With<PrimaryWindow>>();
        let (entity, mut window) = q.single_mut(app.world_mut()).expect("primary window");
        window.set_physical_cursor_position(Some(at.as_dvec2()));
        entity
    };
    app.world_mut().write_message(MouseWheel {
        unit: MouseScrollUnit::Line,
        x: 0.0,
        y: -lines,
        window: window_entity,
        phase: TouchPhase::Moved,
    });
    for _ in 0..2 {
        app.update();
    }
    app.world()
        .entity(pane)
        .get::<ScrollPosition>()
        .expect("scroll position")
        .y
}

/// Checks that the pane is taller than its content allows and that the wheel moves it.
fn check_scrolls(mut app: App) {
    let (pane, size, content, centre) = pane_metrics(&mut app);
    assert!(
        content.y > size.y,
        "the pane shows all its rows (content {content} within size {size}): nothing to scroll"
    );
    let scrolled = wheel_over(&mut app, pane, centre, 10.0);
    assert!(
        scrolled > 0.0,
        "the wheel did not scroll the pane (position {scrolled})"
    );
}

#[test]
fn the_settings_screen_scrolls_at_100_percent_ui_scale() {
    check_scrolls(settings_screen_app("screen-100", 1.0));
}

#[test]
fn the_settings_screen_scrolls_at_200_percent_ui_scale() {
    check_scrolls(settings_screen_app("screen-200", 2.0));
}

#[test]
fn the_pause_settings_overlay_scrolls_at_100_percent_ui_scale() {
    check_scrolls(settings_overlay_app("overlay-100", 1.0));
}

#[test]
fn the_pause_settings_overlay_scrolls_at_200_percent_ui_scale() {
    check_scrolls(settings_overlay_app("overlay-200", 2.0));
}
