//! Unit tests of `opts-game/src/route_progress.rs`.

use super::*;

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
fn the_first_stop_is_reached_from_the_start() {
    assert_eq!(reached_stop(&stops(&[7, 8, 9]), 0, 7), None);
    assert_eq!(reached_stop(&stops(&[7, 8, 9]), 0, 8), Some(1));
}

#[test]
fn the_next_stops_count_and_the_current_one_does_not() {
    let s = stops(&[1, 2, 3, 4, 5, 6]);
    assert_eq!(reached_stop(&s, 1, 2), None);
    assert_eq!(reached_stop(&s, 1, 3), Some(2));
    assert_eq!(reached_stop(&s, 1, 5), Some(4));
    assert_eq!(reached_stop(&s, 1, 6), None, "too far ahead");
    assert_eq!(reached_stop(&s, 4, 1), None, "behind");
}
