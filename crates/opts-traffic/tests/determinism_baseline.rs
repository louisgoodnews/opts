//! Bit-equality baseline for the traffic step (M-0184, docs/src/architecture/determinism-replays.md §6).
//!
//! The same scenario, run twice in one process with the same seed, must produce the same state hash
//! after the same number of steps. Changing the initial speed must change the hash, so the test
//! cannot pass trivially. Later work (N2 worker counts, C5 scalar against SIMD) extends this test.

use glam::DVec2;
use opts_traffic::{
    ConnectParams, IdmParams, LaneGraph, LaneKind, LaneSegment, Obstacle, TrafficWorld,
};

/// Fixed simulation tick of the game, seconds (64 Hz).
const DT: f64 = 1.0 / 64.0;
/// Steps per run: ten seconds of simulated time.
const STEPS: usize = 640;
/// Parallel synthetic roads, each 2 km long and 10 m from its neighbour.
const ROADS: usize = 4;
/// Agents per road, 20 m apart.
const PER_ROAD: usize = 50;
/// Golden hash of the baseline scenario, pinned before the M-0185 changes; every change must keep it.
const GOLDEN: u64 = 18389852141914090204;
/// Seed of the world's random choices.
const SEED: u64 = 184;

/// FNV-1a 64-bit offset basis and prime.
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// Feeds the eight bytes of `value` into the FNV-1a hash `h`.
fn feed(h: &mut u64, value: u64) {
    for byte in value.to_le_bytes() {
        *h ^= u64::from(byte);
        *h = h.wrapping_mul(FNV_PRIME);
    }
}

/// Builds the scenario with `speed` as the initial speed of every agent, runs it for [`STEPS`]
/// steps and returns the state hash.
fn run(speed: f64, seed: u64) -> u64 {
    let segments: Vec<LaneSegment> = (0..ROADS)
        .map(|r| {
            let start = DVec2::new(r as f64 * 10.0, 0.0);
            LaneSegment::straight(start, 0.0, 2_000.0, LaneKind::Road)
        })
        .collect();
    let graph = LaneGraph::build(&segments, &ConnectParams::default());
    let lanes: Vec<_> = graph.lane_ids().collect();
    let mut world = TrafficWorld::new(graph, seed);
    for lane in &lanes {
        for k in 0..PER_ROAD {
            world
                .spawn(*lane, k as f64 * 20.0, speed, IdmParams::default())
                .expect("the spacing leaves room for every agent");
        }
    }
    // Obstacles across the roads, so that the phantom scan does real work (M-0185).
    world.set_obstacles(
        (0..6)
            .map(|k| Obstacle {
                centre: DVec2::new((k % ROADS) as f64 * 10.0, 400.0 + k as f64 * 200.0),
                heading: 0.0,
                length: 4.5,
                width: 2.0,
                velocity: DVec2::ZERO,
            })
            .collect(),
    );
    for _ in 0..STEPS {
        world.step(DT);
    }
    let mut agents: Vec<_> = world.agents().iter().collect();
    agents.sort_by_key(|a| a.id.0);
    let mut h = FNV_OFFSET;
    for a in agents {
        feed(&mut h, a.id.0);
        feed(&mut h, u64::from(a.lane.0));
        feed(&mut h, a.s.to_bits());
        feed(&mut h, a.speed.to_bits());
        feed(&mut h, a.accel.to_bits());
        feed(&mut h, a.lateral.to_bits());
    }
    assert!(
        world.phantom_count() > 0,
        "the obstacles must block some lane"
    );
    h
}

#[test]
fn one_worker_against_itself_gives_the_same_hash() {
    let first = run(10.0, SEED);
    assert_eq!(first, GOLDEN, "pinned hash changed");
    let second = run(10.0, SEED);
    assert_eq!(
        first, second,
        "the same scenario and seed must reproduce the same bits"
    );
}

#[test]
fn the_hash_sees_a_change_in_the_scenario() {
    assert_ne!(
        run(10.0, SEED),
        run(10.5, SEED),
        "a different initial speed must change the state hash"
    );
}
