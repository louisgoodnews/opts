//! Trailing debounce of file events: a path is released once it has been quiet for the window, or
//! after the cap if it never gets quiet.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Longest a path is held back however busy it is.
pub const MAX_HOLD: Duration = Duration::from_secs(2);

/// Collects file events and releases them in bursts.
#[derive(Debug)]
pub struct Debouncer {
    window: Duration,
    pending: HashMap<PathBuf, (Instant, Instant)>,
}

impl Debouncer {
    /// A debouncer with the given quiet period.
    #[must_use]
    pub fn new(window: Duration) -> Self {
        Self {
            window,
            pending: HashMap::new(),
        }
    }

    /// Changes the quiet period.
    pub fn set_window(&mut self, window: Duration) {
        self.window = window;
    }

    /// Records an event for `path` at `now`.
    pub fn push(&mut self, path: PathBuf, now: Instant) {
        self.pending
            .entry(path)
            .and_modify(|(_, last)| *last = now)
            .or_insert((now, now));
    }

    /// Paths that are ready at `now`, removed from the debouncer (sorted for determinism).
    pub fn drain_ready(&mut self, now: Instant) -> Vec<PathBuf> {
        let window = self.window;
        let mut ready: Vec<PathBuf> = self
            .pending
            .iter()
            .filter(|(_, (first, last))| {
                now.duration_since(*last) >= window || now.duration_since(*first) >= MAX_HOLD
            })
            .map(|(p, _)| p.clone())
            .collect();
        ready.sort();
        for p in &ready {
            self.pending.remove(p);
        }
        ready
    }

    /// Whether anything is waiting.
    #[must_use]
    pub fn is_idle(&self) -> bool {
        self.pending.is_empty()
    }
}

#[cfg(test)]
#[path = "tests/unit.rs"]
mod tests;
