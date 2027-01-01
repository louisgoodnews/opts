//! Unit tests of `opts-spatial-zones-core/src/interior.rs`.

use super::*;

#[test]
fn interior_rooms_transition_with_hysteresis_and_no_flapping() {
    let mut tracker = InteriorRoomTracker::new(0.5, 0.5);
    assert_eq!(tracker.active_room(), None);

    // Short spike below enter_m does not flip into Cab.
    assert_eq!(tracker.update(Some(InteriorRoom::Cab), 0.2), None);
    assert_eq!(tracker.active_room(), None);

    assert_eq!(
        tracker.update(Some(InteriorRoom::Cab), 0.4),
        Some((InteriorRoom::Cab, Transition::Entered))
    );
    assert_eq!(tracker.active_room(), Some(InteriorRoom::Cab));

    assert_eq!(
        tracker.update(Some(InteriorRoom::Saloon), 0.6),
        Some((InteriorRoom::Saloon, Transition::Entered))
    );
    assert_eq!(tracker.active_room(), Some(InteriorRoom::Saloon));
}
