//! Substeps, epochs and worlds: equal runs give equal records, and no identity repeats.

use std::collections::HashSet;

use super::*;

#[test]
fn a_call_without_time_is_no_substep() {
    let mut plain = with_stop();
    let mut idle = with_stop();
    let (mut a, mut b) = (plain.event_log().reader(), idle.event_log().reader());
    for _ in 0..250 {
        plain.step(DT);
        for dt in [0.0, -DT, DT, 0.0] {
            idle.step(dt);
        }
    }
    let want = records(&plain, &mut a);
    assert_eq!(want.len(), 1);
    assert_eq!(records(&idle, &mut b), want);
}

#[test]
fn equal_inputs_give_equal_records_and_the_clock_is_not_the_simulation_time() {
    let run = |clock: f64| {
        let mut w = with_stop();
        w.set_clock(clock);
        let mut reader = w.event_log().reader();
        steps(&mut w, 250);
        records(&w, &mut reader).remove(0)
    };
    let (first, later) = (run(1000.0), run(5000.0));
    assert_eq!(first, run(1000.0));
    assert_eq!(first.identity(), later.identity());
    assert_eq!(first.sim_time, later.sim_time);
    let by_steps = (0..first.seq).fold(0.0, |t, _| t + DT);
    assert_eq!(first.sim_time, by_steps);
}

#[test]
fn a_reset_or_a_new_graph_or_a_clone_never_repeats_an_identity() {
    let mut w = with_stop();
    let mut reader = w.event_log().reader();
    steps(&mut w, 250);
    // The same run again: once after a reset in the same session, once in the clone.
    w.reset(graph(), 3, 1);
    add_bus(&mut w, &[(7, 100.0, 20.0)]);
    let mut copy = w.clone();
    let mut copy_reader = copy.event_log().reader();
    steps(&mut w, 250);
    steps(&mut copy, 250);
    assert!(w.replace_graph(graph()).is_empty());
    add_bus(&mut w, &[(7, 60.0, 20.0)]);
    steps(&mut w, 250);
    let mut all = records(&w, &mut reader);
    for (from, to) in [(0, 1), (1, 2)] {
        let told = w.event_log().read(&mut reader).err();
        assert_eq!(told, Some(ReadError::EpochChanged { from, to }));
        all.extend(records(&w, &mut reader));
    }
    assert_eq!(all.iter().map(|r| r.epoch).collect::<Vec<_>>(), [0, 1, 2]);
    assert_eq!((all[0].seq, all[0].source), (all[1].seq, all[1].source));
    assert!(all.iter().all(|r| r.world_id == 2));
    all.extend(records(&copy, &mut copy_reader));
    assert_eq!(all.len(), 4);
    assert_ne!(copy.event_log().world_id(), 2);
    let distinct: HashSet<_> = all.iter().map(EventRecord::identity).collect();
    assert_eq!(distinct.len(), all.len());
}
