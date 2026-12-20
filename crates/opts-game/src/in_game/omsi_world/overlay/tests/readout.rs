//! [`super::super::update_debug_overlay`]: the panel follows its setting and shows the short or
//! the detailed page.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::super::{update_debug_overlay, DebugOverlayText};
use crate::in_game::omsi_world::{DeveloperDetail, WorldStats};

/// Runs the update once over a panel entity and returns its text and visibility.
fn panel(visible: bool, full: bool) -> (String, Visibility) {
    let mut app = App::new();
    app.insert_resource(WorldStats {
        map_name: "Testmap".into(),
        tiles_loaded: 7,
        overlay_visible: visible,
        ..default()
    });
    app.insert_resource(DeveloperDetail { full });
    let e = app
        .world_mut()
        .spawn((Text::new("stale"), Visibility::Visible, DebugOverlayText))
        .id();
    app.world_mut()
        .run_system_once(update_debug_overlay)
        .expect("update_debug_overlay runs");
    let world = app.world();
    let text = world.get::<Text>(e).expect("text").0.clone();
    (text, *world.get::<Visibility>(e).expect("visibility"))
}

#[test]
fn a_hidden_panel_is_hidden_and_keeps_its_text() {
    let (text, vis) = panel(false, false);
    assert_eq!(vis, Visibility::Hidden);
    assert_eq!(text, "stale");
}

#[test]
fn the_short_page_offers_the_details_and_leaves_them_out() {
    let (text, vis) = panel(true, false);
    assert_eq!(vis, Visibility::Visible);
    assert!(
        text.starts_with("[F10 off, Shift+F10 details] map: Testmap\n"),
        "{text}"
    );
    assert!(text.contains("vehicle: none"), "{text}");
    assert!(text.contains("camera  N/A"), "{text}");
    assert!(!text.contains("tiles loaded"), "{text}");
}

#[test]
fn the_detailed_page_adds_the_load_counters() {
    let (text, _) = panel(true, true);
    assert!(
        text.starts_with("[F10 off, Shift+F10 short page] map: Testmap\n"),
        "{text}"
    );
    assert!(text.contains("tiles loaded: 7 (missing 0)"), "{text}");
    assert!(text.contains("vehicle: N/A (0 meshes, 0 verts)"), "{text}");
}
