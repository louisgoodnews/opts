//! The files of a [`Timetables`] as sorted lists, for copies into records (S12). The lookup
//! indexes stay private.

use super::{Timetables, TtTrackEntry, TtTrip};

impl Timetables {
    /// Every trip file by lower-case stem, in name order.
    #[must_use]
    pub fn trip_files(&self) -> Vec<(&str, &TtTrip)> {
        let mut v: Vec<(&str, &TtTrip)> = self.trips.iter().map(|(k, t)| (k.as_str(), t)).collect();
        v.sort_by(|a, b| a.0.cmp(b.0));
        v
    }

    /// Every track file by lower-case stem, in name order.
    #[must_use]
    pub fn track_files(&self) -> Vec<(&str, &[TtTrackEntry])> {
        let mut v: Vec<(&str, &[TtTrackEntry])> = self
            .tracks
            .iter()
            .map(|(k, t)| (k.as_str(), t.as_slice()))
            .collect();
        v.sort_by(|a, b| a.0.cmp(b.0));
        v
    }
}
