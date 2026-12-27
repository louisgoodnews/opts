//! Behaviour of the L2 editing buffer: typing, deletion, selection, clipboard, undo and motion.
//!
//! The buffer has no window, so each case drives it through the public calls the view uses.

use opts_script_lang::{Buffer, Motion};

#[test]
fn typing_and_backspace_move_the_caret() {
    let mut buffer = Buffer::new("");
    buffer.insert("let a");
    buffer.insert("ä = 1");
    assert_eq!(buffer.text(), "let aä = 1");
    buffer.delete_backward();
    assert_eq!(buffer.text(), "let aä = ");
    buffer.move_caret(Motion::DocStart, false);
    buffer.delete_forward();
    assert_eq!(buffer.text(), "et aä = ");
}

#[test]
fn backspace_removes_a_whole_multibyte_character() {
    let mut buffer = Buffer::new("aä");
    buffer.move_caret(Motion::DocEnd, false);
    buffer.delete_backward();
    assert_eq!(buffer.text(), "a");
    buffer.delete_backward();
    buffer.delete_backward();
    assert_eq!(buffer.text(), "");
}

#[test]
fn crlf_is_normalised_on_load_and_paste() {
    let mut buffer = Buffer::new("a\r\nb");
    assert_eq!(buffer.text(), "a\nb");
    buffer.paste("x\r\ny");
    assert_eq!(buffer.text(), "x\nya\nb");
}

#[test]
fn selection_is_replaced_by_insert_and_cut_copy_paste_work() {
    let mut buffer = Buffer::new("one two three");
    buffer.set_caret(4, false);
    buffer.set_caret(7, true);
    assert_eq!(buffer.selected_text(), Some("two"));
    assert_eq!(buffer.copy().as_deref(), Some("two"));
    assert_eq!(buffer.cut().as_deref(), Some("two"));
    assert_eq!(buffer.text(), "one  three");
    buffer.paste("2");
    assert_eq!(buffer.text(), "one 2 three");
    buffer.select_all();
    buffer.insert("z");
    assert_eq!(buffer.text(), "z");
}

#[test]
fn copy_and_cut_without_selection_return_none() {
    let mut buffer = Buffer::new("abc");
    assert_eq!(buffer.copy(), None);
    assert_eq!(buffer.cut(), None);
    assert_eq!(buffer.text(), "abc");
}

#[test]
fn undo_and_redo_restore_text_caret_and_selection() {
    let mut buffer = Buffer::new("");
    buffer.insert("abc");
    buffer.insert("def");
    assert!(buffer.undo());
    assert_eq!(buffer.text(), "abc");
    assert_eq!(buffer.caret(), 3);
    assert!(buffer.redo());
    assert_eq!(buffer.text(), "abcdef");
    assert!(buffer.undo());
    assert!(buffer.undo());
    assert!(!buffer.undo());
    assert_eq!(buffer.text(), "");
}

#[test]
fn a_new_change_clears_redo_and_empty_changes_are_not_recorded() {
    let mut buffer = Buffer::new("a");
    buffer.delete_forward();
    buffer.delete_forward();
    assert!(buffer.undo());
    assert!(!buffer.undo());
    assert_eq!(buffer.text(), "a");
    buffer.insert("b");
    assert!(!buffer.redo());
}

#[test]
fn line_motion_keeps_column_and_clamps_to_short_lines() {
    let mut buffer = Buffer::new("abcdef\nxy\nghijkl");
    buffer.set_caret(5, false);
    assert_eq!(buffer.line_col(), (1, 6));
    buffer.move_caret(Motion::Down, false);
    assert_eq!(buffer.line_col(), (2, 3));
    buffer.move_caret(Motion::Down, false);
    assert_eq!(buffer.line_col(), (3, 3));
    buffer.move_caret(Motion::Up, false);
    buffer.move_caret(Motion::Up, false);
    assert_eq!(buffer.line_col(), (1, 3));
    buffer.move_caret(Motion::LineEnd, false);
    assert_eq!(buffer.line_col(), (1, 7));
    buffer.move_caret(Motion::LineStart, false);
    assert_eq!(buffer.line_col(), (1, 1));
}

#[test]
fn shift_motion_extends_and_plain_left_collapses_selection() {
    let mut buffer = Buffer::new("abcdef");
    buffer.move_caret(Motion::Right, true);
    buffer.move_caret(Motion::Right, true);
    assert_eq!(buffer.selected_text(), Some("ab"));
    buffer.move_caret(Motion::Left, false);
    assert_eq!(buffer.selection(), None);
    assert_eq!(buffer.caret(), 0);
    buffer.move_caret(Motion::DocEnd, false);
    assert_eq!(buffer.caret(), 6);
    assert_eq!(buffer.line_count(), 1);
}

#[test]
fn dirty_flag_follows_load_and_save() {
    let mut buffer = Buffer::new("x");
    assert!(!buffer.is_dirty());
    buffer.insert("y");
    assert!(buffer.is_dirty());
    buffer.mark_saved();
    assert!(!buffer.is_dirty());
    buffer.load("new");
    assert_eq!(buffer.text(), "new");
    assert!(!buffer.undo());
}

#[test]
fn five_hundred_line_script_edits_and_undoes_in_order() {
    let source: String = (0..500).map(|n| format!("let v{n}: int = {n}\n")).collect();
    let mut buffer = Buffer::new(&source);
    assert_eq!(buffer.line_count(), 501);
    buffer.move_caret(Motion::DocEnd, false);
    for _ in 0..600 {
        buffer.insert("x");
    }
    assert_eq!(buffer.text().len(), source.len() + 600);
    let mut undone = 0;
    while buffer.undo() {
        undone += 1;
    }
    // The history keeps the last 500 changes (history.rs, LIMIT).
    assert_eq!(undone, 500);
    assert_eq!(buffer.text().len(), source.len() + 100);
}
