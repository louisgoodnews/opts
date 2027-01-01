//! OPTS-160: the coordinator answers "is this key known" from an index. The answers for a fixed
//! set of operations are written out by hand, and the cost of one lookup must not grow with the
//! queue. No game data is read.

use std::hint::black_box;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use opts_bevy::map_stream::{TileKey, TileParseCoordinator};

/// Queue length of the small coordinator of the timing test.
const SHORT: i32 = 20;
/// Queue length of the long one: 1,000 times the short one.
const LONG: i32 = 20_000;
/// A lookup on the long queue may cost at most this many times one on the short queue. A scan of
/// the queue costs hundreds of times more, an indexed lookup about the same.
const MAX_RATIO: u32 = 20;

/// A coordinator with the tiles `(0, 0)` to `(queued - 1, 0)` waiting; it is never polled.
fn filled(queued: i32) -> TileParseCoordinator {
    let mut c = TileParseCoordinator::new(2);
    for x in 0..queued {
        assert!(c.request((x, 0), PathBuf::from("tile.map")));
    }
    c
}

/// The fastest of several batches of lookups of an unknown key (the fastest batch is the one
/// least disturbed by other programs).
fn lookup_time(c: &TileParseCoordinator) -> Duration {
    (0..9)
        .map(|_| {
            let start = Instant::now();
            for _ in 0..1_000 {
                black_box(c.is_known(black_box((-1, -1))));
            }
            start.elapsed()
        })
        .min()
        .expect("at least one batch")
}

/// Which of the tiles `(0, 0)` to `(7, 0)` are known.
fn known(c: &TileParseCoordinator) -> Vec<i32> {
    (0..8).filter(|x| c.is_known((*x, 0))).collect()
}

#[test]
fn lookup_answers_follow_request_cancel_and_retain() {
    let mut c = filled(6);
    assert_eq!(known(&c), [0, 1, 2, 3, 4, 5]);
    let again: TileKey = (3, 0);
    assert!(!c.request(again, PathBuf::from("tile.map")));
    c.cancel(again);
    c.cancel((7, 0));
    assert_eq!(known(&c), [0, 1, 2, 4, 5]);
    c.retain(|k| k.0 % 2 == 0);
    assert_eq!(known(&c), [0, 2, 4]);
    assert_eq!(c.queued_count(), 3);
    assert!(c.request(again, PathBuf::from("tile.map")));
    assert!(c.request((1, 0), PathBuf::from("tile.map")));
    assert_eq!(known(&c), [0, 1, 2, 3, 4]);
    assert_eq!(c.queued_count(), 5);
    // Started jobs stay known; so do the ones still waiting.
    c.poll();
    assert_eq!(c.running_count(), 2);
    assert_eq!(known(&c), [0, 1, 2, 3, 4]);
    c.retain(|_| false);
    assert_eq!(known(&c), Vec::<i32>::new());
    assert!(c.request(again, PathBuf::from("tile.map")));
}

#[test]
fn lookup_cost_does_not_grow_with_the_queue() {
    let short = lookup_time(&filled(SHORT));
    let long = lookup_time(&filled(LONG));
    assert!(
        long < short * MAX_RATIO,
        "lookup scans the queue: {long:?} with {LONG} queued, {short:?} with {SHORT} queued"
    );
}
