//! Keyboard paging and focus reveal in the Settings pane. The help text says Page Up and Page
//! Down scroll the page, and a focused row must be visible (WCAG 2.4.11); both are checked at
//! 1920 x 1080 on the Graphics page, in the Settings screen.

use bevy::prelude::*;
use bevy::ui::{ComputedNode, ScrollPosition, UiGlobalTransform};
use opts_gui::actions::{ScrollStep, UiAction};
use opts_gui::interaction::focus::FocusEvent;
use opts_gui::prelude::UiId;
use opts_gui::testing::act;

use super::scroll::{pane_metrics, settings_screen_app};

/// The entity with the given `UiId`.
fn entity_with_id(app: &mut App, id: &str) -> Entity {
    app.world_mut()
        .query::<(Entity, &UiId)>()
        .iter(app.world())
        .find(|(_, u)| u.0 == id)
        .map(|(e, _)| e)
        .unwrap_or_else(|| panic!("no entity with id {id}"))
}

/// The box (min, max) of an entity in physical pixels.
fn boxed(app: &App, entity: Entity) -> (Vec2, Vec2) {
    let node = app
        .world()
        .entity(entity)
        .get::<ComputedNode>()
        .expect("node");
    let centre = app
        .world()
        .entity(entity)
        .get::<UiGlobalTransform>()
        .expect("transform")
        .translation;
    (centre - node.size() / 2.0, centre + node.size() / 2.0)
}

/// Page Down with a row of the Graphics page focused moves the pane.
#[test]
fn page_down_scrolls_the_settings_pane() {
    let mut app = settings_screen_app("keys-page", 1.0);
    let (pane, ..) = pane_metrics(&mut app);
    let row = entity_with_id(&mut app, "settings/graphics/graphics.default_fov/down");
    app.world_mut().write_message(FocusEvent::Set(row));
    for _ in 0..3 {
        app.update();
    }
    act(&mut app, UiAction::Scroll(ScrollStep::Page(1)));
    for _ in 0..3 {
        app.update();
    }
    let offset = app
        .world()
        .entity(pane)
        .get::<ScrollPosition>()
        .expect("scroll position")
        .y;
    assert!(
        offset > 0.0,
        "Page Down did not scroll the pane (position {offset})"
    );
}

/// Focusing the lowest row of the Graphics page brings it inside the pane.
#[test]
fn focusing_the_lowest_row_brings_it_into_the_pane() {
    let mut app = settings_screen_app("keys-focus", 1.0);
    let (pane, ..) = pane_metrics(&mut app);
    let row = entity_with_id(
        &mut app,
        "settings/graphics/graphics.exhaust_particles/down",
    );
    app.world_mut().write_message(FocusEvent::Set(row));
    for _ in 0..3 {
        app.update();
    }
    let (pane_min, pane_max) = boxed(&app, pane);
    let (row_min, row_max) = boxed(&app, row);
    assert!(
        row_min.y >= pane_min.y && row_max.y <= pane_max.y,
        "focused row {row_min}..{row_max} is outside the pane {pane_min}..{pane_max}"
    );
}

/// End moves the pane to its end in the Pause -> Settings overlay, as on the Settings screen.
#[test]
fn end_scrolls_the_pane_in_the_pause_overlay() {
    let mut app = super::scroll::settings_overlay_app("keys-overlay-end", 1.0);
    let (pane, ..) = pane_metrics(&mut app);
    let row = entity_with_id(&mut app, "settings/graphics/graphics.default_fov/down");
    app.world_mut().write_message(FocusEvent::Set(row));
    for _ in 0..3 {
        app.update();
    }
    act(&mut app, UiAction::Scroll(ScrollStep::End));
    for _ in 0..3 {
        app.update();
    }
    let offset = app
        .world()
        .entity(pane)
        .get::<ScrollPosition>()
        .expect("scroll position")
        .y;
    assert!(
        offset > 0.0,
        "End did not scroll the overlay pane (position {offset})"
    );
}

/// While the pause menu is open the vehicle menu's gate (`MenuModalActive`) is up. The Settings
/// overlay opened from that menu must still take End, as it does when nothing else is open.
#[test]
fn end_scrolls_the_pause_overlay_while_the_pause_menu_gate_is_up() {
    let mut app = super::scroll::settings_overlay_app("keys-overlay-gate", 1.0);
    app.insert_resource(opts_bevy::reporting::MenuModalActive(true));
    let (pane, ..) = pane_metrics(&mut app);
    let row = entity_with_id(&mut app, "settings/graphics/graphics.default_fov/down");
    app.world_mut().write_message(FocusEvent::Set(row));
    for _ in 0..3 {
        app.update();
    }
    act(&mut app, UiAction::Scroll(ScrollStep::End));
    for _ in 0..3 {
        app.update();
    }
    let offset = app
        .world()
        .entity(pane)
        .get::<ScrollPosition>()
        .expect("scroll position")
        .y;
    assert!(
        offset > 0.0,
        "End did not scroll the overlay pane while the pause gate is up (position {offset})"
    );
}

/// The wheel also works in the overlay while the pause menu's gate is up.
#[test]
fn the_wheel_scrolls_the_pause_overlay_while_the_pause_menu_gate_is_up() {
    let mut app = super::scroll::settings_overlay_app("wheel-overlay-gate", 1.0);
    app.insert_resource(opts_bevy::reporting::MenuModalActive(true));
    let (pane, _, _, centre) = pane_metrics(&mut app);
    let offset = super::scroll::wheel_over(&mut app, pane, centre, 10.0);
    assert!(
        offset > 0.0,
        "the wheel did not scroll the overlay pane while the pause gate is up (position {offset})"
    );
}
