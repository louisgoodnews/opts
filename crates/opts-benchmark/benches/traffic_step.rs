//! Criterion benchmarks of one `TrafficWorld::step` (M-0183, audit §7.2 item 1; ISS-238).
//!
//! The network is built here from code (no map file): parallel 2 km straight roads, 10 m apart,
//! with an agent every 20 m on each road. The world carries static obstacles, set once in the
//! setup, and every iteration steps a fresh clone of that world by one 1/64 s tick (the game's
//! fixed step). The clone is outside the timed part.
//!
//! Groups:
//! - `traffic_step`: 50 obstacles, the M-0183 baseline.
//! - `traffic_obstacle_pass`: agents x obstacles {0, 50, 200}. The obstacle pass is the difference
//!   between 0 and N obstacles.
//! - `traffic_obstacle_parts`: the obstacle pass split into sample build, coarse lane scan and
//!   footprint work, at 200 obstacles. These are replicas of the private functions in
//!   `opts_traffic::obstacles` built from public types; the setup checks that the footprint
//!   replica finds the same number of phantoms as the world does.
//!
//! Run with `cargo bench -p opts-benchmark --no-default-features --bench traffic_step`.

use std::hint::black_box;

use criterion::measurement::WallTime;
use criterion::{
    criterion_group, criterion_main, BatchSize, BenchmarkGroup, BenchmarkId, Criterion,
};
use glam::DVec2;
use opts_traffic::obstacles::AI_HALF_WIDTH_M;
use opts_traffic::{
    ConnectParams, IdmParams, LaneGraph, LaneId, LaneKind, LaneSegment, Obstacle, PathGeometry,
    TrafficWorld,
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
/// Static obstacles on the network in the `traffic_step` baseline.
const OBSTACLES: usize = 50;
/// Obstacle counts of the `traffic_obstacle_pass` grid; zero is the baseline.
const OBSTACLE_COUNTS: [usize; 3] = [0, 50, 200];
/// Obstacle count of the `traffic_obstacle_parts` split.
const PARTS_OBSTACLES: usize = 200;
/// Initial agent speed, m/s.
const SPEED: f64 = 10.0;
/// The agent counts benched.
const AGENT_COUNTS: [usize; 3] = [1_000, 5_000, 10_000];
/// Sampling step along a lane (m); replica of the private `STEP_M` in `opts_traffic::obstacles`.
const STEP_M: f64 = 1.0;
/// Samples per block of the footprint scan; replica of the private `BLOCK` in `footprint.rs`.
const BLOCK: usize = 32;

/// Builds the synthetic network and places `agents` agents on it, with `obstacle_count` obstacles.
fn world(agents: usize, obstacle_count: usize) -> TrafficWorld {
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

/// Times one step of `base` (a clone per iteration, the first step untimed).
fn bench_step(group: &mut BenchmarkGroup<'_, WallTime>, id: BenchmarkId, base: &TrafficWorld) {
    group.bench_with_input(id, base, |b, base| {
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

fn traffic_step(c: &mut Criterion) {
    let mut group = c.benchmark_group("traffic_step");
    for &agents in &AGENT_COUNTS {
        let base = world(agents, OBSTACLES);
        let id = BenchmarkId::from_parameter(format!("{agents}_agents_{OBSTACLES}_obstacles"));
        bench_step(&mut group, id, &base);
    }
    group.finish();
}

fn traffic_obstacle_pass(c: &mut Criterion) {
    let mut group = c.benchmark_group("traffic_obstacle_pass");
    for &agents in &AGENT_COUNTS {
        for &count in &OBSTACLE_COUNTS {
            let base = world(agents, count);
            let id = BenchmarkId::from_parameter(format!("{agents}_agents_{count}_obstacles"));
            bench_step(&mut group, id, &base);
        }
    }
    group.finish();
}

/// Replica of `arc_samples` (the private `footprint` module): a lane's samples, one per `STEP_M`.
fn arc_samples(length: f64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut s = 0.0;
    while s <= length + 1e-9 {
        out.push(s);
        s += STEP_M;
    }
    out
}

/// Replica of the sample build of `add_phantoms`: every lane's samples, as the pass keeps them.
fn sample_build(graph: &LaneGraph) -> Vec<(LaneId, Vec<f64>)> {
    graph
        .lane_ids()
        .filter_map(|id| Some((id, arc_samples(graph.lane(id)?.geometry.length))))
        .collect()
}

/// Replica of the coarse lane scan: (obstacle index, grid index) of every lane whose middle is
/// close enough to a footprint to be walked.
fn coarse_scan(
    graph: &LaneGraph,
    grids: &[(LaneId, Vec<f64>)],
    obstacles: &[Obstacle],
) -> Vec<(usize, usize)> {
    let mut hits = Vec::new();
    for (oi, o) in obstacles.iter().enumerate() {
        let reach = o.length * 0.5 + o.width + 4.0;
        for (gi, (id, _)) in grids.iter().enumerate() {
            let Some(lane) = graph.lane(*id) else {
                continue;
            };
            let g = &lane.geometry;
            if g.point_at(g.length * 0.5).distance(o.centre) <= g.length * 0.5 + reach {
                hits.push((oi, gi));
            }
        }
    }
    hits
}

/// Replica of `footprint_span` (the private `footprint` module): the sample range inside `o`.
fn footprint_span(
    g: &PathGeometry,
    samples: &[f64],
    o: &Obstacle,
    axis: DVec2,
    right: DVec2,
) -> (f64, f64) {
    let reach =
        (o.length * 0.5).hypot(o.width * 0.5 + AI_HALF_WIDTH_M) + BLOCK as f64 * STEP_M + 1.0;
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for block in samples.chunks(BLOCK) {
        if (g.point_at(block[0]) - o.centre).length() > reach {
            continue;
        }
        for &s in block {
            let r = g.point_at(s) - o.centre;
            if r.dot(axis).abs() <= o.length * 0.5
                && r.dot(right).abs() <= o.width * 0.5 + AI_HALF_WIDTH_M
            {
                lo = lo.min(s);
                hi = hi.max(s);
            }
        }
    }
    (lo, hi)
}

/// Replica of the footprint work over the coarse hits; returns how many lanes are blocked.
fn footprint_work(
    graph: &LaneGraph,
    grids: &[(LaneId, Vec<f64>)],
    obstacles: &[Obstacle],
    hits: &[(usize, usize)],
) -> usize {
    hits.iter()
        .filter(|&&(oi, gi)| {
            let o = &obstacles[oi];
            let Some(lane) = graph.lane(grids[gi].0) else {
                return false;
            };
            let axis = DVec2::new(o.heading.sin(), o.heading.cos());
            let right = DVec2::new(o.heading.cos(), -o.heading.sin());
            let (lo, hi) = footprint_span(&lane.geometry, &grids[gi].1, o, axis, right);
            lo <= hi
        })
        .count()
}

fn traffic_obstacle_parts(c: &mut Criterion) {
    let mut group = c.benchmark_group("traffic_obstacle_parts");
    for &agents in &AGENT_COUNTS {
        let mut base = world(agents, PARTS_OBSTACLES);
        base.step(DT);
        let graph = base.graph();
        let obs = base.obstacles();
        let grids = sample_build(graph);
        let hits = coarse_scan(graph, &grids, obs);
        let blocked = footprint_work(graph, &grids, obs, &hits);
        assert_eq!(
            blocked,
            base.phantom_count(),
            "the footprint replica finds the phantoms the world creates"
        );
        let label = format!("{agents}_agents_{PARTS_OBSTACLES}_obstacles");
        group.bench_function(BenchmarkId::new("sample_build", &label), |b| {
            b.iter(|| black_box(sample_build(black_box(graph))).len());
        });
        group.bench_function(BenchmarkId::new("coarse_scan", &label), |b| {
            b.iter(|| black_box(coarse_scan(black_box(graph), &grids, black_box(obs))).len());
        });
        group.bench_function(BenchmarkId::new("footprint", &label), |b| {
            b.iter(|| footprint_work(black_box(graph), &grids, black_box(obs), black_box(&hits)));
        });
    }
    group.finish();
}

criterion_group!(
    benches,
    traffic_step,
    traffic_obstacle_pass,
    traffic_obstacle_parts
);
criterion_main!(benches);
