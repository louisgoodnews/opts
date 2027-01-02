//! What is published: one fact per arrival, and nothing else.

use super::*;

#[test]
fn every_stop_of_the_running_order_gives_one_arrival_with_its_ordinal() {
    let mut w = named_world(1024);
    let id = add_bus(&mut w, &[(1, 80.0, 2.0), (1, 160.0, 2.0), (2, 240.0, 2.0)]);
    let mut reader = w.event_log().reader();
    steps(&mut w, 900);
    let seen = records(&w, &mut reader);
    let got: Vec<_> = seen.iter().map(|r| (station(r), r.source)).collect();
    let source = |stop_ordinal| opts_traffic::EventSource {
        agent: id,
        stop_ordinal,
    };
    assert_eq!(got, [(1, source(0)), (1, source(1)), (2, source(2))]);
}

#[test]
fn a_zero_dwell_stop_arrives_before_it_departs() {
    // The scheduled departure lies in the past, then 5 s after the arrival: one substep, then many.
    for wait in [0.0, 5.0] {
        let mut probe = with_stop();
        steps(&mut probe, 250);
        let mut w = named_world(1024);
        let id = add_bus(&mut w, &[]);
        let arrival = arrival_clock(&mut probe);
        w.push_stop(id, StopPoint::new(7, LaneId(0), 100.0, 0.0, arrival + wait));
        let mut reader = w.event_log().reader();
        steps(&mut w, 300);
        let events = w.drain_events();
        let [TrafficEvent::ArrivedAtStop { clock: a, .. }, TrafficEvent::DepartedStop { clock: d, .. }, ..] =
            events[..]
        else {
            panic!("arrival, then departure: {events:?}");
        };
        assert!(d - a >= wait && d - a < wait + 2.0 * DT, "{a} {d}");
        assert_eq!(arrivals_seen(&w, &mut reader), [7]);
    }
}

/// The clock of the first arrival that `w` has buffered.
fn arrival_clock(w: &mut TrafficWorld) -> f64 {
    let clock = |e: TrafficEvent| match e {
        TrafficEvent::ArrivedAtStop { clock, .. } => Some(clock),
        _ => None,
    };
    w.drain_events().into_iter().find_map(clock).unwrap()
}

#[test]
fn nothing_is_published_without_an_arrival() {
    let mut w = world(&[straight(0.0, 200.0), straight(200.0, 200.0)]);
    let mut reader = w.event_log().reader();
    // Past its stop: missed. Then standing at a stop for a long time: no second arrival.
    let id = w.spawn(LaneId(1), 50.0, 8.0, IdmParams::default()).unwrap();
    w.push_stop(id, StopPoint::new(9, LaneId(0), 100.0, 5.0, 0.0));
    w.push_stop(id, StopPoint::new(8, LaneId(1), 150.0, 1e9, 0.0));
    w.set_clock(50.0);
    steps(&mut w, 10);
    assert_eq!(arrivals_seen(&w, &mut reader), [0; 0]);
    steps(&mut w, 2000);
    let seen = records(&w, &mut reader);
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert_eq!((station(&seen[0]), seen[0].source.stop_ordinal), (8, 1));
}

#[test]
fn a_stuck_vehicle_ends_its_substep_without_losing_the_arrival() {
    let alone = {
        let mut w = with_stop();
        let mut reader = w.event_log().reader();
        steps(&mut w, 250);
        records(&w, &mut reader)
    };
    // The other vehicle is removed some substeps before the arrival, and in the very same one.
    for before in [10, 0] {
        let mut w = with_stop();
        let blocker = w
            .spawn(LaneId(0), 300.0, 0.0, IdmParams::default())
            .unwrap();
        w.set_external_accel(blocker, Some(-1.0));
        w.set_stuck_after((alone[0].seq - before) as f64 * DT - DT / 2.0);
        let mut reader = w.event_log().reader();
        steps(&mut w, alone[0].seq as usize);
        assert_eq!(records(&w, &mut reader), alone, "{before} substeps before");
        let stuck =
            |e: &TrafficEvent| matches!(e, TrafficEvent::Stuck { id, .. } if *id == blocker);
        assert!(w.drain_events().iter().any(stuck));
    }
}

#[test]
fn a_vehicle_outside_the_traffic_publishes_nothing() {
    let mut w = with_stop();
    let mut reader = w.event_log().reader();
    w.set_obstacles(vec![Obstacle {
        centre: DVec2::new(0.0, 300.0),
        heading: 0.0,
        length: 12.0,
        width: 2.5,
        velocity: DVec2::ZERO,
    }]);
    steps(&mut w, 250);
    assert!(w.phantom_count() > 0);
    assert_eq!(arrivals_seen(&w, &mut reader), [7]);
}
