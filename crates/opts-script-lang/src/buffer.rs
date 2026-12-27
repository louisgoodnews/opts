//! Editing buffer of the script editor (L2, no engine): text, caret, selection, clipboard, undo.
//!
//! The buffer holds one script as text. Positions are byte offsets that always sit on a
//! character boundary. Lines are separated by `\n`; `\r\n` becomes `\n` when text enters the
//! buffer. The buffer knows nothing of drawing, scrolling or keys: the view maps keys and
//! pointers to these calls. Movement is in [`motion`], undo steps are in [`history`].

mod chars;
mod history;
mod motion;

use chars::{clamp_boundary, next_boundary, normalise, prev_boundary};
use history::{History, Snapshot};
use std::ops::Range;

pub use motion::Motion;

/// One script's text with a caret, an optional selection and an undo history.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Buffer {
    text: String,
    caret: usize,
    /// The other end of the selection; `None` when nothing is selected.
    anchor: Option<usize>,
    history: History,
    /// The text as last loaded or saved, for [`Buffer::is_dirty`].
    saved: String,
}

impl Buffer {
    /// Creates a buffer holding `text`, with the caret at the start and no history.
    pub fn new(text: &str) -> Self {
        let text = normalise(text);
        Self {
            saved: text.clone(),
            text,
            ..Self::default()
        }
    }

    /// Replaces the whole text, as on opening a file. Clears the caret, selection and history.
    pub fn load(&mut self, text: &str) {
        *self = Self::new(text);
    }

    /// The text, with `\n` line ends.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Caret position as a byte offset.
    pub fn caret(&self) -> usize {
        self.caret
    }

    /// The selected byte range, or `None` when the selection is empty.
    pub fn selection(&self) -> Option<Range<usize>> {
        let anchor = self.anchor?;
        (anchor != self.caret).then(|| anchor.min(self.caret)..anchor.max(self.caret))
    }

    /// The selected text, or `None` when nothing is selected.
    pub fn selected_text(&self) -> Option<&str> {
        self.selection().map(|range| &self.text[range])
    }

    /// Moves the caret to `offset` (clamped to the text). With `extend` the selection grows
    /// from the old caret; without it the selection is dropped.
    pub fn set_caret(&mut self, offset: usize, extend: bool) {
        let offset = clamp_boundary(&self.text, offset);
        self.anchor = if extend {
            self.anchor.or(Some(self.caret))
        } else {
            None
        };
        self.caret = offset;
    }

    /// Selects the whole text, with the caret at the end.
    pub fn select_all(&mut self) {
        self.anchor = Some(0);
        self.caret = self.text.len();
    }

    /// Inserts `text` at the caret, replacing the selection if there is one.
    pub fn insert(&mut self, text: &str) {
        let range = self.selection().unwrap_or(self.caret..self.caret);
        self.replace(range, &normalise(text));
    }

    /// Deletes the selection, or the character before the caret.
    pub fn delete_backward(&mut self) {
        let range = self
            .selection()
            .unwrap_or_else(|| prev_boundary(&self.text, self.caret)..self.caret);
        self.replace(range, "");
    }

    /// Deletes the selection, or the character after the caret.
    pub fn delete_forward(&mut self) {
        let range = self
            .selection()
            .unwrap_or_else(|| self.caret..next_boundary(&self.text, self.caret));
        self.replace(range, "");
    }

    /// Returns the selected text and deletes it. `None` when nothing is selected.
    pub fn cut(&mut self) -> Option<String> {
        let copied = self.copy()?;
        self.insert("");
        Some(copied)
    }

    /// Returns the selected text. `None` when nothing is selected.
    pub fn copy(&self) -> Option<String> {
        self.selected_text().map(str::to_owned)
    }

    /// Pastes `text` in place of the selection. Same as [`Buffer::insert`].
    pub fn paste(&mut self, text: &str) {
        self.insert(text);
    }

    /// Undoes the last change. Returns `false` when there is nothing to undo.
    pub fn undo(&mut self) -> bool {
        let now = self.snapshot();
        match self.history.undo(now) {
            Some(before) => self.restore(before),
            None => return false,
        }
        true
    }

    /// Redoes the last undone change. Returns `false` when there is nothing to redo.
    pub fn redo(&mut self) -> bool {
        let now = self.snapshot();
        match self.history.redo(now) {
            Some(after) => self.restore(after),
            None => return false,
        }
        true
    }

    /// True when the text differs from the last load or [`Buffer::mark_saved`].
    pub fn is_dirty(&self) -> bool {
        self.text != self.saved
    }

    /// Records the current text as saved, so [`Buffer::is_dirty`] reads `false`.
    pub fn mark_saved(&mut self) {
        self.saved = self.text.clone();
    }

    /// Replaces `range` with `with` and records the old state for undo. The caret ends after
    /// the new text. An empty change leaves the history untouched.
    fn replace(&mut self, range: Range<usize>, with: &str) {
        if range.is_empty() && with.is_empty() {
            return;
        }
        self.history.record(self.snapshot());
        self.text.replace_range(range.clone(), with);
        self.caret = range.start + with.len();
        self.anchor = None;
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            text: self.text.clone(),
            caret: self.caret,
            anchor: self.anchor,
        }
    }

    fn restore(&mut self, snapshot: Snapshot) {
        self.text = snapshot.text;
        self.caret = snapshot.caret;
        self.anchor = snapshot.anchor;
    }
}
