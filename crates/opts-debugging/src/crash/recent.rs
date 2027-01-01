//! Bounded ring buffer of the most recent log lines, kept for crash reports.
//!
//! The caller pushes every log line it wants in a crash report. When the buffer is full the
//! oldest line is dropped, so memory use stays fixed however long the process runs.

use std::collections::VecDeque;

/// The number of lines [`RecentLines`] keeps.
pub const RECENT_LINE_CAPACITY: usize = 200;

/// A fixed-capacity buffer that keeps the last [`RECENT_LINE_CAPACITY`] lines pushed into it.
///
/// # Examples
///
/// ```
/// let mut lines = opts_debugging::crash::RecentLines::new();
/// lines.push("loaded map");
/// assert_eq!(lines.snapshot(), vec!["loaded map".to_string()]);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecentLines {
    lines: VecDeque<String>,
}

impl RecentLines {
    /// Creates an empty buffer.
    #[must_use]
    pub fn new() -> Self {
        Self {
            lines: VecDeque::with_capacity(RECENT_LINE_CAPACITY),
        }
    }

    /// Appends a line; when the buffer is full the oldest line is dropped first.
    pub fn push(&mut self, line: impl Into<String>) {
        if self.lines.len() == RECENT_LINE_CAPACITY {
            self.lines.pop_front();
        }
        self.lines.push_back(line.into());
    }

    /// Returns a copy of the kept lines, oldest first.
    #[must_use]
    pub fn snapshot(&self) -> Vec<String> {
        self.lines.iter().cloned().collect()
    }

    /// Returns how many lines are kept.
    #[must_use]
    pub fn len(&self) -> usize {
        self.lines.len()
    }

    /// Returns `true` when no line is kept.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }
}

#[cfg(test)]
#[path = "recent/tests/unit.rs"]
mod tests;
