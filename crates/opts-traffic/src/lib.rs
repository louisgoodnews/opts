//! # `opts-traffic` — AI road traffic for OPTS
//!
//! Pure Rust and deterministic, like `opts-sim`: no Bevy, no I/O. The crate turns the `[path]`
//! lanes of OMSI splines and junction objects into a directed [`LaneGraph`], moves
//! [`Agent`]s along it with the Intelligent Driver Model ([`idm`]) and reports the pedal and
//! indicator commands a vehicle script expects ([`DriverCommand`]).
//!
//! Design, data flow and open questions: `docs/src/architecture/ai-traffic.md`.
//!
//! ```
//! use opts_traffic::{ConnectParams, LaneGraph, LaneKind, LaneSegment, TrafficWorld};
//! use glam::DVec2;
//!
//! // Two 100 m straight segments heading north, end to end.
//! let seg = |y: f64| LaneSegment::straight(DVec2::new(0.0, y), 0.0, 100.0, LaneKind::Road);
//! let graph = LaneGraph::build(&[seg(0.0), seg(100.0)], &ConnectParams::default());
//! let mut world = TrafficWorld::new(graph, 1);
//! let first = world.graph().lane_ids().next().unwrap();
//! let id = world.spawn(first, 0.0, 0.0, Default::default()).unwrap();
//! for _ in 0..100 {
//!     world.step(0.1);
//! }
//! assert!(world.agent(id).is_some_and(|a| a.speed > 5.0));
//! ```

#![deny(unsafe_code)]
#![warn(missing_docs)]

pub mod agent;
pub mod course;
pub mod event_log;
pub mod input;
pub mod lanechange;
pub mod obstacles;
pub mod rightofway;
// The lane graph lives in `opts-traffic-lanes`; these re-exports keep `opts_traffic::graph` and
// the other lane paths.
pub use opts_signals as signals;
pub use opts_traffic_lanes::{conflict, density, geometry, graph, neighbours, rng};
pub mod source;
pub use opts_traffic_weather as weather;

pub use agent::{
    Agent, AgentId, Blinker, DriverCommand, StopPoint, TrafficEvent, TrafficStats, TrafficWorld,
    HARD_BRAKE, LANE_CHANGE_DURATION_S,
};
pub use conflict::{Conflict, ConflictKind};
pub use course::{
    course_from_trip, CourseDraft, CourseGap, CourseLane, ElementIndex, ElementKind, Lookup,
    Resolution, ResolvedLane,
};
pub use density::{
    group_targets, weighted_pick, DensityCurve, LaneDensity, MAX_DENSITY_GROUPS, MEDIUM_DENSITY,
};
pub use event_log::{
    ArrivedAtStop, EventIdentity, EventLog, EventLogConfig, EventLogStats, EventPayload,
    EventReader, EventRecord, EventSource, EventType, Gap, ReadError,
};
pub use geometry::PathGeometry;
pub use graph::{
    ConnectParams, CourseProgress, CourseState, Direction, Elevation, Lane, LaneCandidate,
    LaneGraph, LaneId, LaneKind, LaneMatch, LaneMatcher, LaneRules, LaneSegment, MatchParams,
    SpawnError,
};
pub use idm::{IdmParams, VehicleClass};
pub use neighbours::{Neighbour, Side};
pub use obstacles::Obstacle;
/// The car-following law lives in `opts-car-following`; this alias keeps `opts_traffic::idm` working.
pub use opts_car_following as idm;
pub use opts_vehicle_traits::{Calibration, IdmFromTraits, VehicleKind, VehicleTraits};
pub use rightofway::{precedence, Precedence};
pub use rng::Rng;
pub use signals::{Aspect, SignalKey, SignalProgram};
pub use source::{segments_from_tile, signals_from_tile, tile_origin, PathSource};
