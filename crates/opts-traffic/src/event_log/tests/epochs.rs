//! What a reader gets when the world is reset between its reads.

use super::*;

/// The read result for an epoch change.
fn changed(from: u32, to: u32) -> Result<Vec<u32>, ReadError> {
    Err(ReadError::EpochChanged { from, to })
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
fn unread_records_of_the_old_epoch_come_before_the_change() {
    let mut l = log(4);
    let mut reader = l.reader();
    arrive(&mut l, 1);
    arrive(&mut l, 2);
    l.start_epoch();
    arrive(&mut l, 3);
    assert_eq!(stations(&l, &mut reader), Ok(vec![1, 2]));
    assert_eq!(stations(&l, &mut reader), changed(0, 1));
    assert_eq!(stations(&l, &mut reader), Ok(vec![3]));
    assert_eq!(stations(&l, &mut reader), Ok(vec![]));
}

#[test]
fn a_change_is_reported_before_the_new_epoch_has_records() {
    let mut l = log(4);
    let mut reader = l.reader();
    l.start_epoch();
    assert_eq!(stations(&l, &mut reader), changed(0, 1));
    assert_eq!(stations(&l, &mut reader), Ok(vec![]));
    arrive(&mut l, 1);
    assert_eq!(stations(&l, &mut reader), Ok(vec![1]));
}

#[test]
fn a_gap_comes_before_the_epoch_change() {
    let mut l = log(2);
    let mut reader = l.reader();
    for station in 1..=3 {
        arrive(&mut l, station);
    }
    l.start_epoch();
    arrive(&mut l, 4);
    let gap = Gap {
        first_missing: 0,
        next_available: 2,
    };
    assert_eq!(stations(&l, &mut reader), Err(ReadError::Gap(gap)));
    assert_eq!(stations(&l, &mut reader), Ok(vec![3]));
    assert_eq!(stations(&l, &mut reader), changed(0, 1));
    assert_eq!(stations(&l, &mut reader), Ok(vec![4]));
}

#[test]
fn a_gap_over_the_whole_old_epoch_is_followed_by_the_change() {
    let mut l = log(2);
    let mut reader = l.reader();
    arrive(&mut l, 1);
    l.start_epoch();
    arrive(&mut l, 2);
    arrive(&mut l, 3);
    let gap = Gap {
        first_missing: 0,
        next_available: 1,
    };
    assert_eq!(stations(&l, &mut reader), Err(ReadError::Gap(gap)));
    assert_eq!(stations(&l, &mut reader), changed(0, 1));
    assert_eq!(stations(&l, &mut reader), Ok(vec![2, 3]));
}

#[test]
fn a_reader_made_after_a_reset_is_not_told_of_it() {
    let mut l = log(4);
    arrive(&mut l, 1);
    l.start_epoch();
    let mut reader = l.reader();
    assert_eq!(stations(&l, &mut reader), Ok(vec![]));
    arrive(&mut l, 2);
    assert_eq!(stations(&l, &mut reader), Ok(vec![2]));
}

#[test]
fn two_resets_without_a_record_between_are_one_change() {
    let mut l = log(4);
    let mut reader = l.reader();
    arrive(&mut l, 1);
    assert_eq!(stations(&l, &mut reader), Ok(vec![1]));
    l.start_epoch();
    l.start_epoch();
    arrive(&mut l, 2);
    assert_eq!(stations(&l, &mut reader), changed(0, 2));
    assert_eq!(stations(&l, &mut reader), Ok(vec![2]));
    let error = ReadError::EpochChanged { from: 0, to: 2 };
    let text = "the traffic world went from epoch 0 to epoch 2";
    assert_eq!(error.to_string(), text);
}

#[test]
fn an_epoch_between_two_resets_keeps_its_unread_records() {
    let mut l = log(4);
    let mut reader = l.reader();
    l.start_epoch();
    arrive(&mut l, 1);
    l.start_epoch();
    arrive(&mut l, 2);
    assert_eq!(stations(&l, &mut reader), changed(0, 1));
    assert_eq!(stations(&l, &mut reader), Ok(vec![1]));
    assert_eq!(stations(&l, &mut reader), changed(1, 2));
    assert_eq!(stations(&l, &mut reader), Ok(vec![2]));
}
