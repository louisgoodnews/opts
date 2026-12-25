//! Snapshot undo for a spike buffer: Bevy 0.20 `EditableText` has none of its own.
//! Whole-text snapshots are enough to show that undo can sit beside the widget; a real editor
//! would record deltas in an engine-agnostic buffer.

use bevy::text::{EditableText, FontCx, LayoutCx};

/// Text and caret/selection (byte offsets) at one moment.
#[derive(Clone, PartialEq, Debug)]
pub struct Snapshot {
    /// The whole buffer.
    pub text: String,
    /// Selection anchor, in bytes.
    pub anchor: usize,
    /// Selection focus (the caret), in bytes.
    pub focus: usize,
}

impl Snapshot {
    /// Reads the current state of the widget.
    pub fn of(input: &EditableText) -> Self {
        let selection = input.editor().raw_selection();
        Self {
            text: input.value().to_string(),
            anchor: selection.anchor().index(),
            focus: selection.focus().index(),
        }
    }

    /// Writes the state back into the widget.
    pub fn restore(&self, input: &mut EditableText, fonts: &mut FontCx, layouts: &mut LayoutCx) {
        input.editor_mut().set_text(&self.text);
        let mut driver = input.editor_mut().driver(fonts, &mut layouts.0);
        driver.refresh_layout();
        driver.select_byte_range(self.anchor, self.focus);
    }
}

/// Linear undo and redo over snapshots.
#[derive(Default)]
pub struct History {
    past: Vec<Snapshot>,
    future: Vec<Snapshot>,
}

impl History {
    /// Remembers the state before an edit and drops the redo branch.
    pub fn record(&mut self, before: Snapshot) {
        self.past.push(before);
        self.future.clear();
    }

    /// The state to restore for one undo step, given the current one.
    pub fn undo(&mut self, now: Snapshot) -> Option<Snapshot> {
        let previous = self.past.pop()?;
        self.future.push(now);
        Some(previous)
    }

    /// The state to restore for one redo step, given the current one.
    pub fn redo(&mut self, now: Snapshot) -> Option<Snapshot> {
        let next = self.future.pop()?;
        self.past.push(now);
        Some(next)
    }
}
