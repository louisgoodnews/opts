//! Traffic world container, speed limits, graph replacement, and agent spawning.

use super::*;
use crate::event_log::{EventLog, EventLogConfig};

mod access;
mod clock;
mod replace;
mod spawn;
mod speed;
mod weather;

/// Lane graph plus the agents driving on it.
///
/// A clone drives on like the original but publishes as a world of its own: its event log has a
/// new `world_id` and starts empty (the `Clone` of [`EventLog`]).
#[derive(Debug, Clone)]
pub struct TrafficWorld {
    pub(crate) graph: LaneGraph,
    pub(crate) agents: Vec<Agent>,
    next_id: u64,
    pub(crate) rng: Rng,
    pub(crate) events: Vec<TrafficEvent>,
    /// The canonical facts; this world is their only publisher.
    pub(crate) log: EventLog,
    /// Simulation time in seconds since the world was created.
    pub(crate) time: f64,
    /// Clock time (seconds of the day) at simulation time zero.
    clock_base: f64,
    pub(super) signals: HashMap<SignalKey, SignalProgram>,
    /// Speed limit (m/s) assumed on lanes without one.
    open_road_speed: f64,
    /// Vehicles outside the traffic ([`crate::obstacles`]).
    pub(crate) obstacles: Vec<crate::obstacles::Obstacle>,
    /// Phantom agents of the last step (diagnostics).
    pub(crate) last_phantoms: usize,
    /// Agents per lane of the current step, kept between steps so its lists are reused.
    pub(crate) by_lane: HashMap<LaneId, Vec<usize>>,
    /// Seconds standing without a light ahead after which an agent counts as stuck.
    pub(super) stuck_after_s: f64,
    /// Counters for the behaviour audit ([`TrafficStats`]).
    pub(crate) stats: TrafficStats,
    /// Road grip and visibility every driver sees (M-0117).
    pub(crate) weather: crate::weather::WeatherState,
}

/// Behaviour counters since the world was created (M-0111 audit).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TrafficStats {
    /// Times an agent's deceleration first exceeded [`HARD_BRAKE`] (m/s²).
    pub hard_brakes: u64,
    /// Lane changes that were due but found no gap and were dropped.
    pub lane_change_aborts: u64,
}

/// Deceleration (m/s², magnitude) above which a braking counts as hard.
pub const HARD_BRAKE: f64 = 3.0;

impl TrafficWorld {
    /// Creates an empty world; `seed` fixes every random choice (route branches). Lane changes
    /// draw no random number. Its event log has the default configuration; a host that reads the
    /// log names the session and the world with [`Self::with_event_log`].
    #[must_use]
    pub fn new(graph: LaneGraph, seed: u64) -> Self {
        Self::with_event_log(graph, seed, EventLogConfig::default())
    }

    /// Like [`Self::new`], with the identity and the capacity of the event log.
    #[must_use]
    pub fn with_event_log(graph: LaneGraph, seed: u64, config: EventLogConfig) -> Self {
        Self::build(graph, seed, EventLog::new(config))
    }

    /// Starts over for session `session_id`, like a new world with `graph` and `seed`. The world
    /// keeps its `world_id` and its event log, which starts a new epoch: readers keep their place
    /// and are told ([`crate::ReadError::EpochChanged`]), and no identity repeats.
    pub fn reset(&mut self, graph: LaneGraph, seed: u64, session_id: u64) {
        let mut log = std::mem::take(&mut self.log);
        log.start_session(session_id);
        *self = Self::build(graph, seed, log);
    }

    fn build(graph: LaneGraph, seed: u64, log: EventLog) -> Self {
        Self {
            graph,
            agents: Vec::new(),
            next_id: 1,
            rng: Rng::new(seed),
            events: Vec::new(),
            log,
            stuck_after_s: STUCK_AFTER_S,
            time: 0.0,
            clock_base: 0.0,
            signals: HashMap::new(),
            open_road_speed: opts_car_following::OPEN_ROAD_SPEED,
            obstacles: Vec::new(),
            last_phantoms: 0,
            by_lane: HashMap::new(),
            stats: TrafficStats::default(),
            weather: crate::weather::WeatherState::default(),
        }
    }

    /// Behaviour counters since the world was created.
    #[must_use]
    pub fn stats(&self) -> TrafficStats {
        self.stats
    }
}
