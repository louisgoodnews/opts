//! Identity and capacity of a log, chosen when its world is created.

use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicU64, Ordering};

/// Records a log holds unless its host chooses another capacity (ADR-0062, owner condition 1).
pub const DEFAULT_EVENT_CAPACITY: NonZeroUsize = NonZeroUsize::new(1024).unwrap();

/// World ids with this bit are given out by this crate, those without it by the host.
const OWN_WORLD_BIT: u64 = 1 << 63;

/// An id no other world of this process has: for clones and for worlds without a host's id.
fn own_world_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    OWN_WORLD_BIT | NEXT.fetch_add(1, Ordering::Relaxed)
}

/// Who publishes into a log, and how many records the log holds.
#[derive(Debug, PartialEq, Eq)]
pub struct EventLogConfig {
    session_id: u64,
    world_id: u64,
    capacity: NonZeroUsize,
}

impl EventLogConfig {
    /// A log of [`DEFAULT_EVENT_CAPACITY`] records for the host's `session_id` and `world_id`.
    /// The host must not give two live worlds the same `world_id`.
    ///
    /// `None` when `world_id` is `2^63` or more: those ids are reserved for cloned worlds, so a
    /// clone can never get an id that the host uses.
    #[must_use]
    pub fn new(session_id: u64, world_id: u64) -> Option<Self> {
        (world_id & OWN_WORLD_BIT == 0).then_some(Self {
            session_id,
            world_id,
            capacity: DEFAULT_EVENT_CAPACITY,
        })
    }

    /// The same log with room for `capacity` records.
    #[must_use]
    pub fn with_capacity(mut self, capacity: NonZeroUsize) -> Self {
        self.capacity = capacity;
        self
    }

    /// The session the records are published for.
    #[must_use]
    pub fn session_id(&self) -> u64 {
        self.session_id
    }

    /// The world that publishes.
    #[must_use]
    pub fn world_id(&self) -> u64 {
        self.world_id
    }

    /// Records the log holds.
    #[must_use]
    pub fn capacity(&self) -> NonZeroUsize {
        self.capacity
    }

    pub(super) fn set_session(&mut self, session_id: u64) {
        self.session_id = session_id;
    }

    /// The configuration of a clone's log: the same, with a `world_id` of its own.
    pub(super) fn for_clone(&self) -> Self {
        Self {
            session_id: self.session_id,
            world_id: own_world_id(),
            capacity: self.capacity,
        }
    }
}

/// Session 0 and a `world_id` that no other world of this process has.
impl Default for EventLogConfig {
    fn default() -> Self {
        Self {
            session_id: 0,
            world_id: own_world_id(),
            capacity: DEFAULT_EVENT_CAPACITY,
        }
    }
}
