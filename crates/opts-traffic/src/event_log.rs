//! The append-only log of canonical simulation facts of one traffic world (ADR-0062).
//!
//! The traffic world is the only publisher. It appends an [`EventRecord`] when a transition is
//! complete; any number of readers look at the records through their own [`EventReader`] and none
//! can take a record away from another. The log is a ring: it holds the newest
//! [`EventLogConfig::capacity`] records and is **not** a persistent history. A reader that falls
//! behind the ring gets a [`Gap`] instead of a silent loss, and one whose world was reset gets
//! [`ReadError::EpochChanged`] before the first record of the new epoch. [`EventLogStats`] counts
//! the records that were overwritten.
//!
//! The first slice publishes one fact, [`EventType::TrafficArrivedAtStop`]. Every other
//! [`crate::TrafficEvent`] is reported by [`crate::TrafficWorld::drain_events`] only.
//!
//! Reading borrows the world, so nothing can publish or step it during delivery:
//!
//! ```compile_fail,E0502
//! # use opts_traffic::{LaneGraph, TrafficWorld};
//! let mut world = TrafficWorld::new(LaneGraph::default(), 1);
//! let mut reader = world.event_log().reader();
//! for _record in world.event_log().read(&mut reader).unwrap() {
//!     world.step(0.1);
//! }
//! ```

use std::collections::VecDeque;

mod config;
mod reader;
mod record;

pub use config::{EventLogConfig, DEFAULT_EVENT_CAPACITY};
pub use reader::{EventReader, Gap, ReadError};
pub use record::{
    ArrivedAtStop, EventIdentity, EventPayload, EventRecord, EventSource, EventType,
    ARRIVED_AT_STOP_SCHEMA,
};

/// How full the ring is and how much it has overwritten.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EventLogStats {
    /// Records the ring can hold.
    pub capacity: usize,
    /// Records it holds now.
    pub retained: usize,
    /// The most records it ever held at once.
    pub high_water: usize,
    /// Records overwritten since the log was created, read or not.
    pub overflowed: u64,
}

impl EventLogStats {
    /// The share of the ring in use, `0..=1`.
    #[must_use]
    pub fn utilisation(&self) -> f64 {
        self.retained as f64 / self.capacity.max(1) as f64
    }
}

/// The ring of records, with the identity and the substep count the next record gets.
///
/// Positions in the log count every record ever appended. They go on across epochs, so a reader
/// keeps its place when the world is reset; it is told of the new epoch by
/// [`ReadError::EpochChanged`].
#[derive(Debug)]
pub struct EventLog {
    config: EventLogConfig,
    epoch: u32,
    /// Completed substeps of this epoch.
    seq: u64,
    /// Sum of the applied substep `dt` of this epoch (s).
    sim_time: f64,
    records: VecDeque<EventRecord>,
    high_water: usize,
    /// Position of the oldest retained record: the number of records overwritten so far.
    first: u64,
}

impl EventLog {
    pub(crate) fn new(config: EventLogConfig) -> Self {
        Self {
            config,
            epoch: 0,
            seq: 0,
            sim_time: 0.0,
            records: VecDeque::new(),
            high_water: 0,
            first: 0,
        }
    }

    /// The session the records are published for.
    #[must_use]
    pub fn session_id(&self) -> u64 {
        self.config.session_id()
    }

    /// The world that publishes here.
    #[must_use]
    pub fn world_id(&self) -> u64 {
        self.config.world_id()
    }

    /// The current epoch: every reset and every graph replacement starts a new one.
    #[must_use]
    pub fn epoch(&self) -> u32 {
        self.epoch
    }

    /// Utilisation and overflow diagnostics.
    #[must_use]
    pub fn stats(&self) -> EventLogStats {
        EventLogStats {
            capacity: self.config.capacity().get(),
            retained: self.records.len(),
            high_water: self.high_water,
            overflowed: self.first,
        }
    }

    /// Position the next record will get.
    fn end(&self) -> u64 {
        self.first + self.records.len() as u64
    }

    /// Starts a new epoch: substeps and simulation time count from zero again. The retained
    /// records stay readable.
    pub(crate) fn start_epoch(&mut self) {
        self.epoch += 1;
        self.seq = 0;
        self.sim_time = 0.0;
    }

    /// Starts a new epoch for the session `session_id`.
    pub(crate) fn start_session(&mut self, session_id: u64) {
        self.config.set_session(session_id);
        self.start_epoch();
    }

    /// Counts a substep of `dt` seconds; the records published next belong to it.
    pub(crate) fn begin_substep(&mut self, dt: f64) {
        self.seq += 1;
        self.sim_time += dt;
    }

    /// Appends a fact of the current substep. A full ring overwrites its oldest record, which
    /// the statistics count and a reader that still needed it is told.
    pub(crate) fn publish(&mut self, source: EventSource, payload: EventPayload) {
        if self.records.len() == self.config.capacity().get() {
            self.records.pop_front();
            self.first += 1;
        }
        self.records.push_back(EventRecord {
            event_type: payload.event_type(),
            schema_version: payload.schema_version(),
            session_id: self.config.session_id(),
            world_id: self.config.world_id(),
            epoch: self.epoch,
            seq: self.seq,
            source,
            sim_time: self.sim_time,
            payload,
        });
        self.high_water = self.high_water.max(self.records.len());
    }
}

impl Default for EventLog {
    fn default() -> Self {
        Self::new(EventLogConfig::default())
    }
}

/// The log of a cloned world: a new `world_id` and no records, because the retained ones belong
/// to the original. Session and capacity are kept.
impl Clone for EventLog {
    fn clone(&self) -> Self {
        Self::new(self.config.for_clone())
    }
}

#[cfg(test)]
#[path = "event_log/tests/unit.rs"]
mod tests;
