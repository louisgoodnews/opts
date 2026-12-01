//! Alighting at the stop of the bus's run that the rider wants (M-0154): a rider for stop 2 of a
//! three-stop run gets off at stop 2 and not before; without that stop the ride length counts.

use super::*;

/// Three stops; the bus is at stop 0 and a rider who boards there wants stop 2.
#[test]
fn a_rider_for_stop_2_of_three_gets_off_at_stop_2_and_not_before() {
    let mut s = sim(0.0, 0.0, 5);
    s.arrive_at_run_stop(0, 3);
    let id = s.board(30, 1, 0).expect("entry");
    s.set_alight(id, 2);
    run(&mut s, 30.0, &open());
    assert_eq!(s.humans_inside(), 1, "boarded at stop 0");
    s.take_events();
    s.arrive_at_run_stop(1, 3);
    run(&mut s, 30.0, &open());
    assert_eq!(s.humans_inside(), 1, "stop 1 is not the rider's stop");
    assert!(s.take_events().is_empty(), "nobody has got off at stop 1");
    s.arrive_at_run_stop(2, 3);
    run(&mut s, 30.0, &open());
    assert_eq!(s.humans_inside(), 0, "the rider gets off at stop 2");
    let ev = s.take_events();
    assert!(ev
        .iter()
        .any(|e| matches!(e, Event::Alighted { exit: 0, .. })));
}

/// The rider's ride length is one stop: without the run's stop the first arrival is the exit. The
/// coupling to stop 2 keeps the same rider on past stop 1, so the coupling is what changes it.
#[test]
fn the_run_stop_replaces_the_ride_length() {
    let mut coupled = sim(0.0, 0.0, 5);
    coupled.arrive_at_run_stop(0, 3);
    let id = coupled.board(30, 1, 0).expect("entry");
    coupled.set_alight(id, 2);
    run(&mut coupled, 30.0, &open());
    coupled.arrive_at_run_stop(1, 3);
    run(&mut coupled, 30.0, &open());
    assert_eq!(coupled.humans_inside(), 1, "stop 1: the rider rides on");

    let mut counted = sim(0.0, 0.0, 5);
    counted.arrive_at_run_stop(0, 3);
    counted.board(30, 1, 0);
    run(&mut counted, 30.0, &open());
    counted.arrive_at_run_stop(1, 3);
    run(&mut counted, 30.0, &open());
    assert_eq!(
        counted.humans_inside(),
        0,
        "the ride length of one ends at stop 1"
    );
}

#[test]
fn the_rider_asks_for_the_exit_when_their_stop_is_the_next_one() {
    let mut s = sim(0.0, 0.0, 5);
    s.arrive_at_run_stop(0, 3);
    let id = s.board(30, 1, 0).expect("entry");
    s.set_alight(id, 2);
    run(&mut s, 30.0, &open());
    s.arrive_at_run_stop(1, 3);
    assert_eq!(s.stop_requests(), vec![true], "stop 2 is the next stop");
}
