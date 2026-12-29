//! Vehicle-local interior room tracker reusing [`ZoneTracker`] (M-0206, VBL acoustics).

use crate::tracker::{Transition, ZoneTracker};

/// Vehicle-local acoustic room names aligned with VBL (`room exterior / cab / saloon / bellows`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InteriorRoom {
    /// Driver's cab.
    Cab,
    /// Main passenger saloon.
    Saloon,
    /// Articulated bellows vestibule.
    Bellows,
}

/// Tracks which interior room (if any) a listener occupies inside a vehicle, reusing
/// [`ZoneTracker`] hysteresis for each room so doorway edges do not flap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InteriorRoomTracker {
    cab: ZoneTracker,
    saloon: ZoneTracker,
    bellows: ZoneTracker,
}

impl InteriorRoomTracker {
    /// Creates a tracker starting outside all rooms with `enter_m` / `leave_m` hysteresis (m).
    #[must_use]
    pub fn new(enter_m: f32, leave_m: f32) -> Self {
        Self {
            cab: ZoneTracker::new(enter_m, leave_m),
            saloon: ZoneTracker::new(enter_m, leave_m),
            bellows: ZoneTracker::new(enter_m, leave_m),
        }
    }

    /// Returns the currently active interior room, or `None` when exterior.
    #[must_use]
    pub fn active_room(&self) -> Option<InteriorRoom> {
        if self.cab.inside() {
            Some(InteriorRoom::Cab)
        } else if self.bellows.inside() {
            Some(InteriorRoom::Bellows)
        } else if self.saloon.inside() {
            Some(InteriorRoom::Saloon)
        } else {
            None
        }
    }

    /// Feeds one room-sample update and returns the room transition, if any.
    pub fn update(
        &mut self,
        sample: Option<InteriorRoom>,
        advance_m: f32,
    ) -> Option<(InteriorRoom, Transition)> {
        let mut changed = None;
        for (room, tracker) in [
            (InteriorRoom::Cab, &mut self.cab),
            (InteriorRoom::Bellows, &mut self.bellows),
            (InteriorRoom::Saloon, &mut self.saloon),
        ] {
            if let Some(t) = tracker.update(sample == Some(room), advance_m) {
                changed = Some((room, t));
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests {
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
}
