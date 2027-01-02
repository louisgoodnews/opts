//! The typed envelope of a fact (ADR-0062, decision point 4).

use crate::agent::AgentId;

/// Version of the [`ArrivedAtStop`] payload; a change of its fields or their meaning raises it.
pub const ARRIVED_AT_STOP_SCHEMA: u32 = 1;

/// The kind of a fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EventType {
    /// A scheduled agent came to rest at a stop of its running order.
    TrafficArrivedAtStop,
}

impl EventType {
    /// The stable name of the kind, `<domain>.<fact>`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::TrafficArrivedAtStop => "traffic.arrived_at_stop",
        }
    }
}

/// What a fact is about: one occurrence in the life of an agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EventSource {
    /// The agent.
    pub agent: AgentId,
    /// Which stop of the agent's running order, counted from 0. Missed stops count too, so two
    /// visits to one station have different ordinals.
    pub stop_ordinal: u32,
}

/// The data of an arrival, the same as in [`crate::TrafficEvent::ArrivedAtStop`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArrivedAtStop {
    /// The agent.
    pub id: AgentId,
    /// The station.
    pub station: u32,
    /// Time of day (s) the world's clock showed. Order records by `seq`, not by this: the host
    /// sets the clock and may set it back.
    pub clock: f64,
}

/// The data of a fact, by kind.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EventPayload {
    /// Data of [`EventType::TrafficArrivedAtStop`].
    ArrivedAtStop(ArrivedAtStop),
}

impl EventPayload {
    /// The kind this data belongs to.
    #[must_use]
    pub fn event_type(&self) -> EventType {
        match self {
            Self::ArrivedAtStop(_) => EventType::TrafficArrivedAtStop,
        }
    }

    /// The version of this data's layout.
    #[must_use]
    pub fn schema_version(&self) -> u32 {
        match self {
            Self::ArrivedAtStop(_) => ARRIVED_AT_STOP_SCHEMA,
        }
    }
}

/// A published fact. Readers only ever get a shared reference to it.
#[derive(Debug, Clone, PartialEq)]
pub struct EventRecord {
    /// The kind of fact.
    pub event_type: EventType,
    /// Version of the payload's layout.
    pub schema_version: u32,
    /// The host's session.
    pub session_id: u64,
    /// The world that published it.
    pub world_id: u64,
    /// The world's epoch: a reset or a replaced graph starts a new one.
    pub epoch: u32,
    /// The completed substep of the epoch it happened in; the first substep is 1. Facts of one
    /// substep share it and keep the order of the log.
    pub seq: u64,
    /// The occurrence it is about.
    pub source: EventSource,
    /// Simulation time (s): the sum of the substeps' `dt` since the epoch started. Never
    /// wall-clock time or time of day.
    pub sim_time: f64,
    /// The data.
    pub payload: EventPayload,
}

/// The fields that tell a fact from every other one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EventIdentity {
    /// The host's session.
    pub session_id: u64,
    /// The world.
    pub world_id: u64,
    /// The world's epoch.
    pub epoch: u32,
    /// The substep.
    pub seq: u64,
    /// The occurrence.
    pub source: EventSource,
    /// The kind.
    pub event_type: EventType,
}

impl EventRecord {
    /// The identity of this fact.
    #[must_use]
    pub fn identity(&self) -> EventIdentity {
        EventIdentity {
            session_id: self.session_id,
            world_id: self.world_id,
            epoch: self.epoch,
            seq: self.seq,
            source: self.source,
            event_type: self.event_type,
        }
    }
}
