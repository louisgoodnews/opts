//! Caret movement of the editing buffer: characters, lines and the whole text.
//!
//! Up and down keep the column in characters. A line shorter than the column puts the caret at
//! its end. Movement works on bytes that stay on character boundaries.

use super::Buffer;
use super::chars::{next_boundary, prev_boundary};

/// A caret movement the view can request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    /// One character left.
    Left,
    /// One character right.
    Right,
    /// One line up, same column.
    Up,
    /// One line down, same column.
    Down,
    /// Start of the line.
    LineStart,
    /// End of the line.
    LineEnd,
    /// Start of the text.
    DocStart,
    /// End of the text.
    DocEnd,
}

impl Buffer {
    /// Moves the caret. With `extend` the selection grows; without it a selection is dropped,
    /// and Left and Right first collapse it to the nearer end.
    pub fn move_caret(&mut self, motion: Motion, extend: bool) {
        if !extend {
            if let Some(range) = self.selection() {
                match motion {
                    Motion::Left => return self.set_caret(range.start, false),
                    Motion::Right => return self.set_caret(range.end, false),
                    _ => {}
                }
            }
        }
        let target = self.target(motion);
        self.set_caret(target, extend);
    }

    /// Line number (from 1) and column in characters (from 1) of the caret.
    pub fn line_col(&self) -> (usize, usize) {
        let start = line_start(&self.text, self.caret);
        let line = self.text[..start].matches('\n').count() + 1;
        let column = self.text[start..self.caret].chars().count() + 1;
        (line, column)
    }

    /// Number of lines. An empty text has one line.
    pub fn line_count(&self) -> usize {
        self.text.matches('\n').count() + 1
    }

    /// Byte offset that `motion` takes the caret to from its current place.
    fn target(&self, motion: Motion) -> usize {
        let text = &self.text;
        let caret = self.caret;
        match motion {
            Motion::Left => prev_boundary(text, caret),
            Motion::Right => next_boundary(text, caret),
            Motion::LineStart => line_start(text, caret),
            Motion::LineEnd => line_end(text, caret),
            Motion::DocStart => 0,
            Motion::DocEnd => text.len(),
            Motion::Up => {
                let start = line_start(text, caret);
                if start == 0 {
                    return 0;
                }
                let column = column_of(text, start, caret);
                offset_at_column(text, line_start(text, start - 1), start - 1, column)
            }
            Motion::Down => {
                let end = line_end(text, caret);
                if end == text.len() {
                    return end;
                }
                let column = column_of(text, line_start(text, caret), caret);
                let next_start = end + 1;
                offset_at_column(text, next_start, line_end(text, next_start), column)
            }
        }
    }
}

/// Start of the line that holds `offset`.
fn line_start(text: &str, offset: usize) -> usize {
    text[..offset].rfind('\n').map_or(0, |index| index + 1)
}

/// End of the line that holds `offset`: the position of its `\n`, or the text end.
fn line_end(text: &str, offset: usize) -> usize {
    text[offset..]
        .find('\n')
        .map_or(text.len(), |index| offset + index)
}

/// Column in characters of `offset` on the line that starts at `start`.
fn column_of(text: &str, start: usize, offset: usize) -> usize {
    text[start..offset].chars().count()
}

/// Byte offset of character `column` in `start..end`, or `end` if the line is shorter.
fn offset_at_column(text: &str, start: usize, end: usize, column: usize) -> usize {
    text[start..end]
        .char_indices()
        .nth(column)
        .map_or(end, |(index, _)| start + index)
}
