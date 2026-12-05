//! Test copy of `opts-world-load`'s `omsi_input::trip` (keep in step with it): the timetable trip
//! and the track and link lookups of a map, converted for the course lookups of `opts-traffic`.
#![allow(dead_code)]

use opts_core::formats::timetable::{StnLinkEntry, Timetables, TtStation, TtTrackEntry, TtTrip};
use opts_traffic::input::{LinkEntry, LinkInput, StationStop, TrackEntry, TripInput, TripTables};

/// A timetable trip as the course needs it.
#[must_use]
pub fn trip_input(trip: &TtTrip) -> TripInput {
    TripInput {
        name: trip.name.clone(),
        stations: trip.stations.iter().map(station_stop).collect(),
    }
}

fn station_stop(s: &TtStation) -> StationStop {
    StationStop {
        id: s.id,
        legacy: s.legacy,
    }
}

/// The timetable files of a map, read by `opts-traffic`'s course lookups.
pub struct OmsiTables<'a>(pub &'a Timetables);

impl TripTables for OmsiTables<'_> {
    fn track(&self, name: &str) -> Option<Vec<TrackEntry>> {
        self.0
            .track(name)
            .map(|entries| entries.iter().map(track_entry).collect())
    }

    fn link(&self, from: u32, to: u32) -> Option<LinkInput> {
        self.0.link(from, to).map(|link| LinkInput {
            from_id: link.from_id,
            to_id: link.to_id,
            entries: link.entries.iter().map(link_entry).collect(),
        })
    }
}

fn track_entry(e: &TtTrackEntry) -> TrackEntry {
    TrackEntry {
        id: e.id,
        values: e.values,
    }
}

fn link_entry(e: &StnLinkEntry) -> LinkEntry {
    LinkEntry {
        id: e.id,
        b: e.b,
        c: e.c,
    }
}
