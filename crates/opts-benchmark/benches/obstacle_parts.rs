//! The obstacle pass split into its parts (OPTS-238): sample build, coarse lane scan and footprint
//! work, at 200 obstacles and 1k, 5k and 10k agents.
//!
//! The three parts are replicas of the private functions in `opts_traffic::obstacles` and
//! `footprint.rs`, written with public types only; nothing private was made public. The setup
//! checks that the footprint replica finds the same number of phantoms as
//! `TrafficWorld::phantom_count()`.
//!
//! Run with `cargo bench -p opts-benchmark --no-default-features --bench obstacle_parts`.

use std::hint::black_box;

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use glam::DVec2;
use opts_traffic::obstacles::AI_HALF_WIDTH_M;
use opts_traffic::{LaneGraph, LaneId, Obstacle, PathGeometry};

mod traffic_support;
use traffic_support::{world, AGENT_COUNTS, DT};

/// Obstacle count of the split.
const PARTS_OBSTACLES: usize = 200;
/// Sampling step along a lane (m); replica of the private `STEP_M` in `opts_traffic::obstacles`.
const STEP_M: f64 = 1.0;
/// Samples per block of the footprint scan; replica of the private `BLOCK` in `footprint.rs`.
const BLOCK: usize = 32;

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

criterion_group!(benches, traffic_obstacle_parts);
criterion_main!(benches);
