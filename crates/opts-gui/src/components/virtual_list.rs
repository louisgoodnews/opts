//! Windowing arithmetic of a virtualised list (spike verdict in `docs/src/architecture/ui-spikes.md`).
//!
//! Only the pure core exists so far: given a fixed row height, an item count, the scroll offset and
//! the viewport height, [`ListGeometry::visible_range`] says which rows must exist as entities. The entity
//! spawning widget follows with the first screen that needs it.

use std::ops::Range;

/// Geometry of a fixed-row-height list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ListGeometry {
    /// Height of one row in logical pixels (must be positive).
    pub row_height: f32,
    /// Number of items in the model.
    pub item_count: usize,
    /// Rows kept above and below the viewport so scrolling never shows a gap.
    pub overscan: usize,
}

impl ListGeometry {
    /// Total scrollable height of the list.
    pub fn content_height(&self) -> f32 {
        self.row_height * self.item_count as f32
    }

    /// Range of item indices that must be materialised for the given scroll offset and viewport.
    pub fn visible_range(&self, scroll_offset: f32, viewport_height: f32) -> Range<usize> {
        if self.item_count == 0 || self.row_height <= 0.0 || viewport_height <= 0.0 {
            return 0..0;
        }
        let max_offset = (self.content_height() - viewport_height).max(0.0);
        let offset = scroll_offset.clamp(0.0, max_offset);
        let first = (offset / self.row_height).floor() as usize;
        let last = ((offset + viewport_height) / self.row_height).ceil() as usize;
        let start = first.saturating_sub(self.overscan);
        let end = (last + self.overscan).min(self.item_count);
        start.min(end)..end
    }

    /// Scroll offset that brings item `index` fully into view, starting from `scroll_offset`.
    pub fn scroll_to_reveal(&self, index: usize, scroll_offset: f32, viewport_height: f32) -> f32 {
        let top = index as f32 * self.row_height;
        let bottom = top + self.row_height;
        if top < scroll_offset {
            top
        } else if bottom > scroll_offset + viewport_height {
            bottom - viewport_height
        } else {
            scroll_offset
        }
    }
}

#[cfg(test)]
#[path = "virtual_list/tests/unit.rs"]
mod tests;
