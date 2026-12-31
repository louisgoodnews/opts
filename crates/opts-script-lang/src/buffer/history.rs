//! Undo and redo stacks of the editing buffer.
//!
//! Each change stores the whole state before it. Scripts are a few hundred lines, so a copy per
//! change is cheap. The stack keeps the last [`LIMIT`] changes.

/// The most changes kept for undo.
pub(super) const LIMIT: usize = 500;

/// A buffer state: text, caret and selection anchor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Snapshot {
    pub text: String,
    pub caret: usize,
    pub anchor: Option<usize>,
}

/// Undo and redo stacks.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct History {
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
}

impl History {
    /// Records the state before a change. A new change drops the redo stack.
    pub fn record(&mut self, before: Snapshot) {
        self.undo.push(before);
        if self.undo.len() > LIMIT {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    /// Pops the last state for undo; `now` goes on the redo stack.
    pub fn undo(&mut self, now: Snapshot) -> Option<Snapshot> {
        let before = self.undo.pop()?;
        self.redo.push(now);
        Some(before)
    }

    /// Pops the last undone state; `now` goes back on the undo stack.
    pub fn redo(&mut self, now: Snapshot) -> Option<Snapshot> {
        let after = self.redo.pop()?;
        self.undo.push(now);
        Some(after)
    }
}
