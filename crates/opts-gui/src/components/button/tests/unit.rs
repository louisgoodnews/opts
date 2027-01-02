//! Unit tests for `super` (`button.rs`).

use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

#[test]
fn test_button_on_click_and_event() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<ButtonClicked>()
        .add_message::<Activated>()
        .add_systems(Update, button_click_system);

    let clicked = Arc::new(AtomicBool::new(false));
    let clicked_clone = clicked.clone();

    let button_entity = {
        let mut commands = app.world_mut().commands();
        ButtonBuilder::filled("Test")
            .on_click(move |_commands, _entity| {
                clicked_clone.store(true, Ordering::SeqCst);
            })
            .spawn(&mut commands)
    };

    app.update();

    // Simulate an activation (pointer release inside, Confirm, `ui.click`)
    app.world_mut().write_message(Activated(button_entity));

    app.update();

    // Verify callback executed
    assert!(
        clicked.load(Ordering::SeqCst),
        "Button on_click callback should have executed"
    );

    // Verify ButtonClicked event was dispatched
    let events = app.world().resource::<Messages<ButtonClicked>>();
    let mut reader = events.get_cursor();
    let received = reader.read(events).any(|e| e.0 == button_entity);
    assert!(received, "ButtonClicked event should have been dispatched");
}

/// The root plugin, not only [`ButtonPlugin`], draws a disabled text label in the blend of
/// decision 0018 (OPTS-056, audit finding A13).
#[test]
fn the_gui_plugin_draws_a_disabled_text_label_below_the_enabled_one() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        bevy::input::InputPlugin,
    ))
    .init_asset::<Font>()
    .add_plugins(crate::OptsGuiPlugin);
    let mut commands = app.world_mut().commands();
    let button = ButtonBuilder::text("Reset")
        .with_disabled(true)
        .spawn(&mut commands);
    app.update();
    app.update();

    let theme = app.world().resource::<crate::theme::MaterialTheme>();
    let want = text_label_color(&theme.scheme, theme.scheme.kind, true);
    let enabled = text_label_color(&theme.scheme, theme.scheme.kind, false);
    let children = app.world().get::<Children>(button).expect("a label child");
    let drawn = children
        .iter()
        .find_map(|c| app.world().get::<TextColor>(c))
        .expect("a text label")
        .0;
    assert_eq!(drawn, want, "the disabled label is not drawn in the blend");
    assert_ne!(drawn, enabled, "the disabled label looks enabled");

    app.world_mut()
        .entity_mut(button)
        .remove::<crate::interaction::state::Disabled>();
    app.update();
    let children = app.world().get::<Children>(button).expect("a label child");
    let again = children
        .iter()
        .find_map(|c| app.world().get::<TextColor>(c))
        .expect("a text label")
        .0;
    assert_eq!(again, enabled, "a re-enabled label stays dimmed");
}
