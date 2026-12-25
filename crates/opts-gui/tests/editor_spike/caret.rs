//! Caret movement and selection.

use bevy::input::keyboard::Key;

use crate::buffer::{buffer, LINES};
use crate::support::{caret, chord, input, key, spike, CTRL, SHIFT};

#[test]
fn buffer_has_500_lines_and_is_laid_out() {
    let (app, e) = spike();
    let editor = input(&app, e);
    assert_eq!(editor.value().to_string().lines().count(), LINES);
    assert_eq!(editor.viewport.size.x, 600.0);
    assert_eq!(editor.viewport.size.y, 400.0);
}

#[test]
fn arrows_home_end_and_document_ends_move_the_caret() {
    let (mut app, e) = spike();
    let text = buffer();
    let line = |n: usize| text.lines().take(n).map(|l| l.len() + 1).sum::<usize>();
    chord(&mut app, &[CTRL], Key::Home, None);
    assert_eq!(caret(&app, e), 0);
    key(&mut app, Key::ArrowDown);
    assert_eq!(caret(&app, e), line(1));
    key(&mut app, Key::End);
    assert_eq!(caret(&app, e), line(2) - 1);
    key(&mut app, Key::Home);
    assert_eq!(caret(&app, e), line(1));
    key(&mut app, Key::ArrowRight);
    assert_eq!(caret(&app, e), line(1) + 1);
    chord(&mut app, &[CTRL], Key::ArrowRight, None);
    assert!(caret(&app, e) > line(1) + 1, "word movement");
    key(&mut app, Key::ArrowUp);
    assert!(caret(&app, e) < line(1));
    chord(&mut app, &[CTRL], Key::End, None);
    assert_eq!(caret(&app, e), text.len());
}

#[test]
fn shift_extends_the_selection_across_lines() {
    let (mut app, e) = spike();
    let text = buffer();
    chord(&mut app, &[CTRL], Key::Home, None);
    chord(&mut app, &[SHIFT], Key::ArrowDown, None);
    chord(&mut app, &[SHIFT], Key::ArrowDown, None);
    let two_lines: String = text.split_inclusive('\n').take(2).collect();
    assert_eq!(input(&app, e).editor().selected_text(), Some(&*two_lines));
    chord(&mut app, &[CTRL], Key::Character("a".into()), None);
    assert_eq!(input(&app, e).editor().selected_text(), Some(&*text));
}
