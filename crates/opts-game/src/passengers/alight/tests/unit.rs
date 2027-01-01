//! Unit tests of `opts-game/src/passengers/alight.rs`.

use super::*;
use opts_sim::passengers::Rng;

fn stops(ids: &[u32]) -> Vec<ScheduledStop> {
    ids.iter()
        .map(|&station_id| ScheduledStop {
            station_id,
            name: String::new(),
            arrival_s: 0.0,
            departure_s: 0.0,
            distance_m: None,
        })
        .collect()
}

#[test]
fn the_arrival_is_the_current_stop_or_one_the_run_reaches_next() {
    let run = stops(&[7, 8, 9]);
    assert_eq!(arrival_index(&run, 0, 7), Some(0));
    assert_eq!(arrival_index(&run, 0, 8), Some(1));
    assert_eq!(arrival_index(&run, 1, 8), Some(1));
    assert_eq!(arrival_index(&run, 1, 9), Some(2));
    assert_eq!(arrival_index(&run, 1, 99), None, "not in the run");
}

#[test]
fn a_passenger_alights_later_in_the_run_and_never_at_its_last_stop() {
    let mut rng = Rng::new(3);
    for _ in 0..50 {
        let stop = alight_index(0, 3, &mut rng).expect("two later stops");
        assert!(stop == 1 || stop == 2);
    }
    assert_eq!(alight_index(1, 3, &mut rng), Some(2));
    assert_eq!(
        alight_index(2, 3, &mut rng),
        None,
        "the last stop has none after it"
    );
}
