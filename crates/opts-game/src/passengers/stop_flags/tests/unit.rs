//! Unit tests of `opts-game/src/passengers/stop_flags.rs`.

use super::exit_flags;

#[test]
fn a_stop_request_is_flagged_on_the_move_and_met_at_the_stop() {
    assert_eq!(
        exit_flags(vec![false, false], vec![false, true], false),
        vec![false, true],
        "moving: the rider's exit is requested"
    );
    assert_eq!(
        exit_flags(vec![false, false], vec![false, true], true),
        vec![false, false],
        "at the stop: the request is met"
    );
    assert_eq!(
        exit_flags(vec![true, false], vec![false, true], true),
        vec![true, false],
        "at the stop: somebody waiting at the door is still flagged"
    );
}
