//! Criterion benchmark of one `TrafficWorld::step` (M-0183, audit §7.2 item 1).
//!
//! The network is built here from code (no map file): parallel 2 km straight roads, 10 m apart,
//! with an agent every 20 m on each road. The world carries 50 static obstacles, set once in the
//! setup, and every iteration steps a fresh clone of that world by one 1/64 s tick (the game's
//! fixed step). The clone is outside the timed part.
//!
//! The group name and the bench ids carry the parameters: the agent count and the obstacle count.
//! Run with `cargo bench -p opts-benchmark --bench traffic_step`.

use std::hint::black_box;

use criterion::{criterion_group, criterion_main, BatchSize, BenchmarkId, Criterion};
use glam::DVec2;
use opts_traffic::{
    ConnectParams, IdmParams, LaneGraph, LaneId, LaneKind, LaneSegment, Obstacle, TrafficWorld,
};

/// The fixed simulation tick of the game (64 Hz), seconds.
const DT: f64 = 1.0 / 64.0;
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
/// Static obstacles on the network.
const OBSTACLES: usize = 50;
/// Initial agent speed, m/s.
const SPEED: f64 = 10.0;
/// The agent counts benched.
const AGENT_COUNTS: [usize; 3] = [1_000, 5_000, 10_000];

/// Builds the synthetic network and places `agents` agents on it, with [`OBSTACLES`] obstacles.
fn world(agents: usize) -> TrafficWorld {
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
    w.set_obstacles(obstacles(roads));
    assert_eq!(
        w.agents().len(),
        agents,
        "the network holds every requested agent"
    );
    w
}

/// [`OBSTACLES`] stopped vehicle footprints spread over the roads, past the agents' first 1 km.
fn obstacles(roads: usize) -> Vec<Obstacle> {
    (0..OBSTACLES)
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

fn traffic_step(c: &mut Criterion) {
    let mut group = c.benchmark_group("traffic_step");
    for &agents in &AGENT_COUNTS {
        let base = world(agents);
        let id = BenchmarkId::from_parameter(format!("{agents}_agents_{OBSTACLES}_obstacles"));
        group.bench_with_input(id, &base, |b, base| {
            b.iter_batched_ref(
                || {
                    // The first step builds each lane's conflict cache, which the game does once
                    // and keeps; a fresh clone would pay it on every timed step. One untimed step
                    // makes the timed step the steady-state one.
                    let mut w = base.clone();
                    w.step(DT);
                    w
                },
                |w| w.step(black_box(DT)),
                BatchSize::LargeInput,
            );
        });
    }
    group.finish();
}

criterion_group!(benches, traffic_step);
criterion_main!(benches);
