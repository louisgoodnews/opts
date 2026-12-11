//! Criterion benchmark of `TileParseCoordinator::is_known` (M-0183, audit §7.2 item 3).
//!
//! The bench fills the queue with `request` (100, 1 000 and 10 000 tiles) and times `is_known` for
//! a key that is not in the queue. That is the worst case: `is_known` scans every queued entry
//! before it answers no. The audit's quadratic behaviour follows from this scan, because `request`
//! calls `is_known` once for each new tile.
//!
//! Limit: only the public API of `opts_bevy::map_stream` is used. `poll` is not benched, because it
//! starts parse jobs on the async compute pool and those read tile files. The running and finished
//! maps are empty in this bench, so the measured cost is the queue scan alone.
//!
//! The bench ids carry the queue length. Run with
//! `cargo bench -p opts-benchmark --bench coordinator`.

use std::hint::black_box;
use std::path::PathBuf;

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use opts_bevy::map_stream::{TileKey, TileParseCoordinator};

/// Queue lengths benched, tiles.
const QUEUE_LENGTHS: [usize; 3] = [100, 1_000, 10_000];
/// In-flight limit of the coordinator (not used by the timed call).
const MAX_IN_FLIGHT: usize = 8;
/// A tile key that is never queued in this bench (queued keys are `(i, 0)` with `i >= 0`).
const MISSING: TileKey = (-1, -1);

/// A coordinator with `queued` tiles waiting in its queue and nothing running or finished.
fn filled(queued: usize) -> TileParseCoordinator {
    let mut coordinator = TileParseCoordinator::new(MAX_IN_FLIGHT);
    for i in 0..queued {
        let key = (i as i32, 0);
        let added = coordinator.request(key, PathBuf::from("tile.map"));
        assert!(added, "every key is new");
    }
    assert_eq!(coordinator.queued_count(), queued);
    coordinator
}

fn coordinator(c: &mut Criterion) {
    let mut group = c.benchmark_group("coordinator_is_known");
    for &queued in &QUEUE_LENGTHS {
        let coordinator = filled(queued);
        assert!(!coordinator.is_known(MISSING));
        let id = BenchmarkId::from_parameter(format!("{queued}_queued_tiles"));
        group.bench_with_input(id, &coordinator, |b, coordinator| {
            b.iter(|| coordinator.is_known(black_box(MISSING)));
        });
    }
    group.finish();
}

criterion_group!(benches, coordinator);
criterion_main!(benches);
