//! The `TTData` folder copied field by field from the parser's `Timetables` into the records of
//! `opts-model` (S12, R3). The parser reads the files; [`timetables_from_dir`] is the one entry
//! point. The stop copy is in [`super::timetable`].

use std::path::Path;

use opts_model::{
    StnLink, StnLinkEntry, Timetables, TtLine, TtProfile, TtStation, TtTour, TtTourTrip,
    TtTrackEntry, TtTrip,
};
use opts_omsi::formats::timetable as parser;

use super::timetable::busstop_from_parsed;

/// Reads a `TTData` folder with the parser and copies the whole tree.
#[must_use]
pub fn timetables_from_dir(dir: &Path) -> Timetables {
    timetables_from_parsed(&parser::Timetables::load_dir(dir))
}

/// The tree of a parsed folder, copied field by field.
#[must_use]
pub fn timetables_from_parsed(t: &parser::Timetables) -> Timetables {
    Timetables {
        stops: t.stops.iter().map(busstop_from_parsed).collect(),
        lines: t
            .lines
            .iter()
            .map(|(stem, l)| (stem.clone(), line_from_parsed(l)))
            .collect(),
        trips: t
            .trip_files()
            .into_iter()
            .map(|(stem, tr)| (stem.to_string(), trip_from_parsed(tr)))
            .collect(),
        tracks: t
            .track_files()
            .into_iter()
            .map(|(stem, e)| {
                (
                    stem.to_string(),
                    e.iter().map(track_entry_from_parsed).collect(),
                )
            })
            .collect(),
        links: t.links.iter().map(link_from_parsed).collect(),
    }
}

/// One `.ttl` line file, copied field by field.
#[must_use]
pub fn line_from_parsed(l: &parser::TtLine) -> TtLine {
    TtLine {
        priority: l.priority,
        user_allowed: l.user_allowed,
        tours: l.tours.iter().map(tour_from_parsed).collect(),
    }
}

/// One tour of a line file, copied field by field.
#[must_use]
pub fn tour_from_parsed(t: &parser::TtTour) -> TtTour {
    TtTour {
        name: t.name.clone(),
        vehicle_group: t.vehicle_group.clone(),
        number: t.number,
        trips: t.trips.iter().map(tour_trip_from_parsed).collect(),
    }
}

/// One run of a tour, copied field by field.
#[must_use]
pub fn tour_trip_from_parsed(r: &parser::TtTourTrip) -> TtTourTrip {
    TtTourTrip {
        trip: r.trip.clone(),
        profile: r.profile,
        start_min: r.start_min,
    }
}

/// One `.ttp` trip file, copied field by field.
#[must_use]
pub fn trip_from_parsed(t: &parser::TtTrip) -> TtTrip {
    TtTrip {
        name: t.name.clone(),
        title: t.title.clone(),
        line: t.line.clone(),
        stations: t.stations.iter().map(station_from_parsed).collect(),
        profiles: t.profiles.iter().map(profile_from_parsed).collect(),
    }
}

/// One station of a trip, copied field by field.
#[must_use]
pub fn station_from_parsed(s: &parser::TtStation) -> TtStation {
    TtStation {
        id: s.id,
        name: s.name.clone(),
        legacy: s.legacy,
    }
}

/// One timing profile of a trip, copied field by field (the maps are copied as they are).
#[must_use]
pub fn profile_from_parsed(p: &parser::TtProfile) -> TtProfile {
    TtProfile {
        name: p.name.clone(),
        total_min: p.total_min,
        arrival_min: p.arrival_min.clone(),
        departure_min: p.departure_min.clone(),
        other_stopping: p.other_stopping.clone(),
    }
}

/// One `StnLinks.cfg` link, copied field by field.
#[must_use]
pub fn link_from_parsed(l: &parser::StnLink) -> StnLink {
    StnLink {
        from_name: l.from_name.clone(),
        to_name: l.to_name.clone(),
        length_m: l.length_m,
        from_id: l.from_id,
        to_id: l.to_id,
        from_a: l.from_a,
        to_a: l.to_a,
        from_b: l.from_b,
        to_b: l.to_b,
        flag: l.flag,
        last_entry: l.last_entry,
        entries: l.entries.iter().map(link_entry_from_parsed).collect(),
    }
}

/// One piece of path of a link, copied field by field.
#[must_use]
pub fn link_entry_from_parsed(e: &parser::StnLinkEntry) -> StnLinkEntry {
    StnLinkEntry {
        id: e.id,
        b: e.b,
        c: e.c,
        length_m: e.length_m,
        d: e.d,
        e: e.e,
        f: e.f,
    }
}

/// One `.ttr` track entry, copied field by field.
#[must_use]
pub fn track_entry_from_parsed(e: &parser::TtTrackEntry) -> TtTrackEntry {
    TtTrackEntry {
        id: e.id,
        values: e.values,
    }
}
