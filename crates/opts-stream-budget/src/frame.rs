//! Wall-clock budget and entity cap of one frame of streaming work.

use std::time::{Duration, Instant};

/// Most entities a frame of tile streaming spawns (OPTS-157): no further item of a tile subtree
/// starts once the frame has spawned this many; the rest follows in later frames.
pub const TILE_SPAWN_ENTITY_CAP: usize = 500;

/// Wall-clock budget of one frame for streaming work, optionally with an entity cap.
#[derive(Debug, Clone, Copy)]
pub struct FrameBudget {
    limit: Duration,
    start: Instant,
    started: u32,
    entity_cap: usize,
    entities: usize,
}

impl FrameBudget {
    /// A budget of `limit` starting now.
    #[must_use]
    pub fn new(limit: Duration) -> Self {
        Self {
            limit,
            start: Instant::now(),
            started: 0,
            entity_cap: usize::MAX,
            entities: 0,
        }
    }

    /// The same budget, which also stops once `cap` entities are charged (see [`Self::charge`]).
    #[must_use]
    pub fn with_entity_cap(mut self, cap: usize) -> Self {
        self.entity_cap = cap;
        self
    }

    /// Records `entities` spawned by the item that was started last.
    pub fn charge(&mut self, entities: usize) {
        self.entities = self.entities.saturating_add(entities);
    }

    /// Whether another work item may start: always the first one of a frame (progress guarantee),
    /// afterwards while the elapsed time is below the limit and the entities charged are below the
    /// cap. Call once per item you start. An item is not split: the one that reaches the cap may
    /// pass it by its own size.
    pub fn allow(&mut self) -> bool {
        let ok = self.started == 0
            || (self.start.elapsed() < self.limit && self.entities < self.entity_cap);
        if ok {
            self.started += 1;
        }
        ok
    }

    /// Items allowed so far.
    #[must_use]
    pub fn started(&self) -> u32 {
        self.started
    }

    /// Time used so far.
    #[must_use]
    pub fn used(&self) -> Duration {
        self.start.elapsed()
    }
}
