//! Epochs, sessions and the ids of cloned worlds.

use super::*;

#[test]
fn a_new_epoch_counts_from_zero_and_keeps_the_readers_place() {
    let mut l = log(4);
    let mut reader = l.reader();
    arrive(&mut l, 1);
    l.start_session(4);
    arrive(&mut l, 1);
    let records: Vec<_> = l.read(&mut reader).unwrap().collect();
    let [old, new] = records[..] else {
        panic!("both epochs are readable: {records:?}");
    };
    assert_eq!((old.session_id, old.epoch, old.seq), (3, 0, 1));
    assert_eq!((new.session_id, new.epoch, new.seq), (4, 1, 1));
    assert_eq!(old.sim_time, new.sim_time);
    assert_ne!(old.identity(), new.identity());
}

#[test]
fn a_reader_is_told_that_the_world_was_reset_before_it_gets_the_new_records() {
    let mut l = log(4);
    let mut reader = l.reader();
    arrive(&mut l, 1);
    assert_eq!(stations(&l, &mut reader), Ok(vec![1]));
    l.start_session(4);
    arrive(&mut l, 2);
    let told = format!("{:?}", stations(&l, &mut reader));
    assert_eq!(told, "Err(EpochChanged { from: 0, to: 1 })");
    let records: Vec<_> = l.read(&mut reader).unwrap().collect();
    assert_eq!(records.len(), 1);
    assert_eq!((records[0].epoch, records[0].seq), (1, 1));
}

#[test]
fn a_clone_is_another_world_with_an_empty_log() {
    let mut l = log(4);
    arrive(&mut l, 1);
    let mut reader = l.reader();
    let (a, b) = (l.clone(), l.clone());
    assert!(a.world_id() != l.world_id() && a.world_id() != b.world_id());
    assert_eq!((a.session_id(), a.stats().capacity), (3, 4));
    assert_eq!(a.stats().retained, 0);
    let refused = ReadError::OtherWorld {
        reader: 5,
        log: a.world_id(),
    };
    assert_eq!(stations(&a, &mut reader), Err(refused));
}

#[test]
fn a_host_cannot_name_a_world_id_that_clones_get() {
    let clone = log(1).clone().world_id();
    assert!(EventLogConfig::new(0, clone).is_none());
    assert!(EventLogConfig::new(0, (1 << 63) - 1).is_some());
}
