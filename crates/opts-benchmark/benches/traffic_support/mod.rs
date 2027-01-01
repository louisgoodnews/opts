//! The synthetic network and world shared by the traffic step benches (M-0183, OPTS-238).
//!
//! Parallel 2 km straight roads, 10 m apart, with an agent every 20 m on each road. The world is
//! built once per bench; each iteration steps a clone of it.

use glam::DVec2;
use opts_traffic::{
    ConnectParams, IdmParams, LaneGraph, LaneId, LaneKind, LaneSegment, Obstacle, TrafficWorld,
};

/// The fixed simulation tick of the game (64 Hz), seconds.
pub const DT: f64 = 1.0 / 64.0;
/// Fixed seed for the world's random choices.
const SEED: u64 = 183;
/// Length of each synthetic road, metres.
const ROAD_LENGTH_M: f64 = 2_000.0;
/// Distance between neighbouring parallel roads, metres (far beyond the join tolerance).
const ROAD_SPACING_M: f64 = 10.0;
/// Distance between agents on one road, metres.
const AGENT_SPACING_M: f64 = 20.0;
/// Agents per road: the road length divided by the spacing.
const PER_ROAD: usize = (ROAD_LENGTH_M / AGENT_SPACING_M) as usize;
/// Initial agent speed, m/s.
const SPEED: f64 = 10.0;
/// The agent counts benched.
pub const AGENT_COUNTS: [usize; 3] = [1_000, 5_000, 10_000];

/// Builds the synthetic network and places `agents` agents on it, with `obstacle_count` obstacles.
pub fn world(agents: usize, obstacle_count: usize) -> TrafficWorld {
    let roads = agents.div_ceil(PER_ROAD);
    let segments: Vec<LaneSegment> = (0..roads)
        .map(|r| {
            let start = DVec2::new(r as f64 * ROAD_SPACING_M, 0.0);
            LaneSegment::straight(start, 0.0, ROAD_LENGTH_M, LaneKind::Road)
        })
        .collect();
    let graph = LaneGraph::build(&segments, &ConnectParams::default());
    let lanes: Vec<LaneId> = graph.lane_ids().collect();
    let mut w = TrafficWorld::new(graph, SEED);
    'place: for k in 0..PER_ROAD {
        for lane in &lanes {
            if w.agents().len() == agents {
                break 'place;
            }
            let s = k as f64 * AGENT_SPACING_M;
            w.spawn(*lane, s, SPEED, IdmParams::default())
                .expect("the spacing leaves room for every agent");
        }
    }
    w.set_obstacles(obstacles(roads, obstacle_count));
    assert_eq!(
        w.agents().len(),
        agents,
        "the network holds every requested agent"
    );
    w
}

/// `count` stopped vehicle footprints spread over the roads, past the agents' first 1 km.
fn obstacles(roads: usize, count: usize) -> Vec<Obstacle> {
    (0..count)
        .map(|i| Obstacle {
            centre: DVec2::new(
                (i % roads) as f64 * ROAD_SPACING_M,
                1_000.0 + (i / roads) as f64 * 15.0,
            ),
            heading: 0.0,
            length: 4.5,
            width: 2.0,
            velocity: DVec2::ZERO,
        })
        .collect()
}
