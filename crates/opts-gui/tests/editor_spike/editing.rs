//! Typing, clipboard, undo and the cost of one edit.

use std::time::Instant;

use bevy::input::keyboard::Key;
use bevy::prelude::*;
use bevy::text::{EditableText, FontCx, LayoutCx};

use crate::buffer::buffer;
use crate::support::{chord, input, key, spike, CTRL, SHIFT};
use crate::undo::{History, Snapshot};

fn ctrl(app: &mut App, c: &str) {
    chord(app, &[CTRL], Key::Character(c.into()), None);
}

#[test]
fn typing_enter_and_backspace_edit_the_buffer() {
    let (mut app, e) = spike();
    chord(&mut app, &[CTRL], Key::Home, None);
    chord(&mut app, &[], Key::Character("x".into()), Some("x"));
    key(&mut app, Key::Enter);
    assert!(input(&app, e)
        .value()
        .to_string()
        .starts_with("x\nline 001"));
    key(&mut app, Key::Backspace);
    key(&mut app, Key::Backspace);
    assert_eq!(input(&app, e).value().to_string(), buffer());
}

#[test]
fn copy_cut_and_paste_keep_multiple_lines() {
    let (mut app, e) = spike();
    chord(&mut app, &[CTRL], Key::Home, None);
    chord(&mut app, &[SHIFT], Key::ArrowDown, None);
    chord(&mut app, &[SHIFT], Key::ArrowDown, None);
    ctrl(&mut app, "x");
    assert!(input(&app, e).value().to_string().starts_with("line 003"));
    chord(&mut app, &[CTRL], Key::End, None);
    key(&mut app, Key::Enter);
    ctrl(&mut app, "v");
    let text = input(&app, e).value().to_string();
    assert!(text.contains("+ 500;\nline 001"), "pasted at the end");
    assert_eq!(text.matches('\n').count(), 500);
}

#[test]
fn widget_has_no_undo_of_its_own() {
    let (mut app, e) = spike();
    chord(&mut app, &[], Key::Character("x".into()), Some("x"));
    ctrl(&mut app, "z");
    assert!(input(&app, e).value().to_string().starts_with("xline 001"));
}

#[test]
fn snapshot_history_adds_undo_and_redo_with_the_caret() {
    let (mut app, e) = spike();
    chord(&mut app, &[CTRL], Key::Home, None);
    key(&mut app, Key::ArrowDown);
    let mut history = History::default();
    let before = Snapshot::of(input(&app, e));
    history.record(before.clone());
    chord(&mut app, &[], Key::Character("x".into()), Some("x"));
    let after = Snapshot::of(input(&app, e));

    for (from, to) in [(after.clone(), &before), (before.clone(), &after)] {
        let step = if *to == before {
            history.undo(from)
        } else {
            history.redo(from)
        }
        .expect("a step");
        restore(&mut app, e, &step);
        assert_eq!(&Snapshot::of(input(&app, e)), to);
    }
}

fn restore(app: &mut App, e: Entity, step: &Snapshot) {
    let world = app.world_mut();
    world.resource_scope(|world, mut fonts: Mut<FontCx>| {
        world.resource_scope(|world, mut layouts: Mut<LayoutCx>| {
            let mut editor = world.get_mut::<EditableText>(e).expect("editor");
            step.restore(&mut editor, &mut fonts, &mut layouts);
        });
    });
    app.update();
}

#[test]
fn one_keystroke_in_500_lines_stays_interactive() {
    let (mut app, _) = spike();
    let start = Instant::now();
    for _ in 0..20 {
        chord(&mut app, &[], Key::Character("x".into()), Some("x"));
    }
    let per_key = start.elapsed() / 20;
    println!("per keystroke (2 headless frames, no rendering): {per_key:?}");
    assert!(per_key.as_millis() < 100, "{per_key:?}");
}
