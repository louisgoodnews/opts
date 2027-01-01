//! Criterion benchmarks of one `TrafficWorld::step` (M-0183, audit §7.2 item 1; OPTS-238).
//!
//! The network and world come from `traffic_support` (synthetic, no map file). Every iteration
//! steps a fresh clone of the world by one 1/64 s tick (the game's fixed step); the clone is
//! outside the timed part.
//!
//! Groups:
//! - `traffic_step`: 50 obstacles, the M-0183 baseline.
//! - `traffic_obstacle_pass`: agents x obstacles {0, 50, 200}. The obstacle pass is the difference
//!   between 0 and N obstacles. The split of the pass is in `obstacle_parts`.
//!
//! Run with `cargo bench -p opts-benchmark --no-default-features --bench traffic_step`.

use std::hint::black_box;

use criterion::measurement::WallTime;
use criterion::{
    criterion_group, criterion_main, BatchSize, BenchmarkGroup, BenchmarkId, Criterion,
};
use opts_traffic::TrafficWorld;

mod traffic_support;
use traffic_support::{world, AGENT_COUNTS, DT};

/// Static obstacles on the network in the `traffic_step` baseline.
const OBSTACLES: usize = 50;
/// Obstacle counts of the `traffic_obstacle_pass` grid; zero is the baseline.
const OBSTACLE_COUNTS: [usize; 3] = [0, 50, 200];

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

criterion_group!(benches, traffic_step, traffic_obstacle_pass);
criterion_main!(benches);
