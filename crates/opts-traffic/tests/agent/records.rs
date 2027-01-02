//! The arrival fact as its readers see it (ADR-0062, OPTS-366).

use std::num::NonZeroUsize;

use opts_traffic::{EventLogConfig, EventPayload, EventReader, EventRecord, Gap, ReadError};

use super::*;

mod facts;
mod identity;

const DT: f64 = 0.1;

fn graph() -> LaneGraph {
    LaneGraph::build(&[straight(0.0, 400.0)], &ConnectParams::default())
}

/// World 2 of session 1 on one lane, with room for `capacity` records.
fn named_world(capacity: usize) -> TrafficWorld {
    let config = EventLogConfig::new(1, 2).unwrap();
    let config = config.with_capacity(NonZeroUsize::new(capacity).unwrap());
    TrafficWorld::with_event_log(graph(), 3, config)
}

/// Adds a vehicle that stops at each of `stops`: station, metres along the lane and dwell (s).
fn add_bus(w: &mut TrafficWorld, stops: &[(u32, f64, f64)]) -> opts_traffic::AgentId {
    let id = w.spawn(LaneId(0), 0.0, 8.0, IdmParams::default()).unwrap();
    for &(station, s, dwell) in stops {
        w.push_stop(id, StopPoint::new(station, LaneId(0), s, dwell, 0.0));
    }
    id
}

/// One lane with a vehicle that stops at station 7 after 100 m and dwells there.
fn with_stop() -> TrafficWorld {
    let mut w = named_world(1024);
    add_bus(&mut w, &[(7, 100.0, 20.0)]);
    w
}

fn steps(w: &mut TrafficWorld, n: usize) {
    for _ in 0..n {
        w.step(DT);
    }
}

/// The records `reader` has not read yet.
fn records(w: &TrafficWorld, reader: &mut EventReader) -> Vec<EventRecord> {
    w.event_log().read(reader).unwrap().cloned().collect()
}

fn station(r: &EventRecord) -> u32 {
    let EventPayload::ArrivedAtStop(a) = r.payload;
    a.station
}

/// The stations of the arrivals a reader gets that has not read before.
fn arrivals_seen(w: &TrafficWorld, reader: &mut EventReader) -> Vec<u32> {
    records(w, reader).iter().map(station).collect()
}

#[test]
fn a_second_reader_sees_the_same_arrival_as_the_first() {
    let mut w = with_stop();
    let (mut a, mut b) = (w.event_log().reader(), w.event_log().reader());
    steps(&mut w, 250);
    let first = arrivals_seen(&w, &mut a);
    let second = arrivals_seen(&w, &mut b);
    assert_eq!(first, [7], "the vehicle arrived once");
    assert_eq!(second, first, "the first reader took the arrival away");
}

#[test]
fn draining_and_the_log_do_not_affect_each_other() {
    let mut w = with_stop();
    let mut reader = w.event_log().reader();
    steps(&mut w, 250);
    let arrived = |e: &&TrafficEvent| matches!(e, TrafficEvent::ArrivedAtStop { .. });
    let drained = w.drain_events();
    let drained: Vec<_> = drained.iter().filter(arrived).collect();
    let seen = records(&w, &mut reader);
    let EventPayload::ArrivedAtStop(a) = seen[0].payload;
    let (id, station, clock) = (a.id, a.station, a.clock);
    assert_eq!(seen.len(), 1);
    assert_eq!(
        drained,
        [&TrafficEvent::ArrivedAtStop { id, station, clock }]
    );
}

#[test]
fn a_reader_behind_the_ring_is_told_and_a_late_one_starts_at_the_tail() {
    let mut w = named_world(2);
    add_bus(&mut w, &[(1, 80.0, 1.0), (2, 160.0, 1.0), (3, 240.0, 1.0)]);
    let mut lagging = w.event_log().reader();
    steps(&mut w, 900);
    let mut late = w.event_log().reader();
    let gap = Gap {
        first_missing: 0,
        next_available: 1,
    };
    let told = w.event_log().read(&mut lagging).err();
    assert_eq!(told, Some(ReadError::Gap(gap)));
    assert_eq!(arrivals_seen(&w, &mut lagging), [2, 3]);
    assert_eq!(arrivals_seen(&w, &mut late), [0; 0]);
    let stats = w.event_log().stats();
    assert_eq!((stats.high_water, stats.overflowed), (2, 1));
}
