//! The arrival fact as its readers see it (ADR-0062, OPTS-366).

use super::*;

/// One lane with a vehicle that stops at station 7 after 100 m and dwells there.
fn with_stop() -> TrafficWorld {
    let mut w = world(&[straight(0.0, 400.0)]);
    let id = w.spawn(LaneId(0), 0.0, 8.0, IdmParams::default()).unwrap();
    w.push_stop(id, StopPoint::new(7, LaneId(0), 100.0, 20.0, 0.0));
    w
}

/// The stations of the arrivals a reader gets that has not read before.
fn arrivals_seen(w: &mut TrafficWorld) -> Vec<u32> {
    w.drain_events()
        .iter()
        .filter_map(|e| match e {
            TrafficEvent::ArrivedAtStop { station, .. } => Some(*station),
            _ => None,
        })
        .collect()
}

#[test]
fn a_second_reader_sees_the_same_arrival_as_the_first() {
    let mut w = with_stop();
    for _ in 0..250 {
        w.step(0.1);
    }
    let first = arrivals_seen(&mut w);
    let second = arrivals_seen(&mut w);
    assert_eq!(first, [7], "the vehicle arrived once");
    assert_eq!(second, first, "the first reader took the arrival away");
}
