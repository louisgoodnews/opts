//! Unit tests of the event log: the ring, its readers and its identities.

use std::num::NonZeroUsize;

use super::*;
use crate::agent::AgentId;

#[path = "epochs.rs"]
mod epochs;
#[path = "identity.rs"]
mod identity;

/// A log of world 5 in session 3 with room for `capacity` records.
fn log(capacity: usize) -> EventLog {
    let capacity = NonZeroUsize::new(capacity).unwrap();
    EventLog::new(EventLogConfig::new(3, 5).unwrap().with_capacity(capacity))
}

/// Runs a substep in which agent 1 arrives at `station`.
fn arrive(log: &mut EventLog, station: u32) {
    let id = AgentId(1);
    log.begin_substep(0.1);
    log.publish(
        EventSource {
            agent: id,
            stop_ordinal: station,
        },
        EventPayload::ArrivedAtStop(ArrivedAtStop {
            id,
            station,
            clock: 0.0,
        }),
    );
}

/// The stations `reader` gets, or the gap it is told.
fn stations(log: &EventLog, reader: &mut EventReader) -> Result<Vec<u32>, ReadError> {
    Ok(log
        .read(reader)?
        .map(|r| {
            let EventPayload::ArrivedAtStop(a) = r.payload;
            a.station
        })
        .collect())
}

#[test]
fn a_record_carries_every_field_of_the_contract() {
    let mut l = log(4);
    let mut reader = l.reader();
    l.begin_substep(0.25);
    arrive(&mut l, 9);
    let record = l.read(&mut reader).unwrap().next().unwrap().clone();
    assert_eq!(record.event_type.name(), "traffic.arrived_at_stop");
    assert_eq!(record.schema_version, ARRIVED_AT_STOP_SCHEMA);
    assert_eq!((record.session_id, record.world_id), (3, 5));
    assert_eq!((record.epoch, record.seq), (0, 2));
    assert_eq!(
        (record.source.agent, record.source.stop_ordinal),
        (AgentId(1), 9)
    );
    assert!((record.sim_time - 0.35).abs() < 1e-12);
}

#[test]
fn readers_do_not_take_records_from_each_other() {
    let mut l = log(4);
    let (mut a, mut b) = (l.reader(), l.reader());
    arrive(&mut l, 1);
    arrive(&mut l, 2);
    assert_eq!(stations(&l, &mut a), Ok(vec![1, 2]));
    assert_eq!(stations(&l, &mut a), Ok(vec![]));
    assert_eq!(stations(&l, &mut b), Ok(vec![1, 2]));
}

#[test]
fn a_late_reader_starts_at_the_tail() {
    let mut l = log(4);
    arrive(&mut l, 1);
    let mut late = l.reader();
    assert_eq!(stations(&l, &mut late), Ok(vec![]));
    arrive(&mut l, 2);
    assert_eq!(stations(&l, &mut late), Ok(vec![2]));
}

#[test]
fn a_reader_exactly_the_capacity_behind_loses_nothing() {
    let mut l = log(3);
    let mut reader = l.reader();
    for station in 1..=3 {
        arrive(&mut l, station);
    }
    assert_eq!(stations(&l, &mut reader), Ok(vec![1, 2, 3]));
}

#[test]
fn a_lagging_reader_gets_a_gap_and_goes_on_from_the_oldest_record() {
    let mut l = log(3);
    let mut reader = l.reader();
    arrive(&mut l, 1);
    assert_eq!(stations(&l, &mut reader), Ok(vec![1]));
    for station in 2..=6 {
        arrive(&mut l, station);
    }
    let gap = Gap {
        first_missing: 1,
        next_available: 3,
    };
    assert_eq!(stations(&l, &mut reader), Err(ReadError::Gap(gap)));
    assert_eq!(stations(&l, &mut reader), Ok(vec![4, 5, 6]));
    assert_eq!(
        ReadError::Gap(gap).to_string(),
        "the event log overwrote records 1 to 2 before they were read"
    );
}

#[test]
fn overflow_and_utilisation_are_reported() {
    let mut l = log(4);
    assert_eq!((l.stats().retained, l.stats().high_water), (0, 0));
    arrive(&mut l, 1);
    assert!((l.stats().utilisation() - 0.25).abs() < 1e-12);
    for station in 2..=7 {
        arrive(&mut l, station);
    }
    let want = EventLogStats {
        capacity: 4,
        retained: 4,
        high_water: 4,
        overflowed: 3,
    };
    assert_eq!(l.stats(), want);
    assert!((l.stats().utilisation() - 1.0).abs() < 1e-12);
}

#[test]
fn the_default_capacity_is_the_accepted_one() {
    assert_eq!(EventLog::default().stats().capacity, 1024);
}
