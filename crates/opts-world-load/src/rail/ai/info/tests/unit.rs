//! Unit tests of `opts-world-load/src/rail/ai/info.rs`.

use super::*;

#[test]
fn the_snapshot_copies_position_speed_flags_and_the_route_ahead() {
    let mut train = Train::new(7, 12.5, -1);
    train.route = [8, 9].into_iter().collect();
    let info = info_of(false, true, 4.0, &train);
    assert_eq!(
        info,
        AiTrainInfo {
            lane: 7,
            s: 12.5,
            dir: -1,
            speed: 4.0,
            bike: false,
            scheduled: true,
            route: vec![8, 9],
        }
    );
}

#[test]
fn an_unscheduled_rider_has_no_route_and_says_so() {
    let train = Train::new(3, 0.0, 1);
    let info = info_of(true, false, 0.0, &train);
    assert!(info.bike && !info.scheduled && info.route.is_empty());
}
