//! Vertical and horizontal scrolling.

use bevy::input::keyboard::Key;
use bevy::prelude::*;
use opts_gui::testing::wheel;

use crate::support::{chord, input, key, spike, CTRL};
use crate::wheel::scroll_on_wheel;

fn offset(app: &App, e: Entity) -> Vec2 {
    input(app, e).viewport.offset
}

#[test]
fn caret_movement_keeps_the_caret_in_view() {
    let (mut app, e) = spike();
    chord(&mut app, &[CTRL], Key::Home, None);
    assert_eq!(offset(&app, e), Vec2::ZERO);
    chord(&mut app, &[CTRL], Key::End, None);
    let bottom = offset(&app, e).y;
    assert!(bottom > 6000.0, "scrolled to the last line: {bottom}");
    chord(&mut app, &[CTRL], Key::Home, None);
    for _ in 0..40 {
        key(&mut app, Key::ArrowDown);
    }
    let y = offset(&app, e).y;
    assert!(y > 0.0 && y < bottom, "followed the caret: {y}");
}

#[test]
fn ctrl_arrows_scroll_without_moving_the_caret() {
    let (mut app, e) = spike();
    chord(&mut app, &[CTRL], Key::Home, None);
    chord(&mut app, &[CTRL], Key::ArrowDown, None);
    assert!(offset(&app, e).y > 0.0);
    assert_eq!(crate::support::caret(&app, e), 0);
}

#[test]
fn long_lines_scroll_horizontally() {
    let (mut app, e) = spike();
    chord(&mut app, &[CTRL], Key::Home, None);
    for _ in 0..200 {
        chord(&mut app, &[], Key::Character("x".into()), Some("x"));
    }
    assert!(offset(&app, e).x > 0.0);
}

#[test]
fn wheel_needs_our_observer() {
    let (mut app, e) = spike();
    chord(&mut app, &[CTRL], Key::Home, None);
    wheel(app.world_mut(), e, 3.0);
    app.update();
    assert_eq!(offset(&app, e).y, 0.0, "no built-in wheel scrolling");
    app.add_observer(scroll_on_wheel);
    wheel(app.world_mut(), e, 3.0);
    app.update();
    assert!(offset(&app, e).y > 0.0);
}
