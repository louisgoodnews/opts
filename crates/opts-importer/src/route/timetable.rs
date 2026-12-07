//! Timetable records (`Busstops.cfg` entries and the schedule of one run), copied field by field
//! from the parser's `TtBusStop` and `ActiveSchedule` (S12, R3). `parse_busstops` runs in the
//! parser; the copy is [`busstops_from_bytes`].

use opts_model::{ActiveSchedule, ScheduledStop, TtBusStop};
use opts_omsi::formats::timetable as parser;

/// Parses `Busstops.cfg` with the parser (`parse_busstops`) and copies every entry.
#[must_use]
pub fn busstops_from_bytes(bytes: &[u8]) -> Vec<TtBusStop> {
    parser::parse_busstops(bytes)
        .iter()
        .map(busstop_from_parsed)
        .collect()
}

/// One `Busstops.cfg` entry, copied field by field.
#[must_use]
pub fn busstop_from_parsed(s: &parser::TtBusStop) -> TtBusStop {
    TtBusStop {
        name: s.name.clone(),
        group: s.group,
        id: s.id,
        dwell_s: s.dwell_s,
        flag: s.flag,
        chrono: s.chrono.clone(),
    }
}

/// The schedule of one run, copied field by field, stops included.
#[must_use]
pub fn schedule_from_parsed(s: &parser::ActiveSchedule) -> ActiveSchedule {
    ActiveSchedule {
        line_file: s.line_file.clone(),
        tour: s.tour.clone(),
        trip: s.trip.clone(),
        title: s.title.clone(),
        line: s.line.clone(),
        start_s: s.start_s,
        stops: s.stops.iter().map(stop_from_parsed).collect(),
    }
}

/// One stop of a scheduled run, copied field by field.
#[must_use]
pub fn stop_from_parsed(s: &parser::ScheduledStop) -> ScheduledStop {
    ScheduledStop {
        station_id: s.station_id,
        name: s.name.clone(),
        arrival_s: s.arrival_s,
        departure_s: s.departure_s,
        distance_m: s.distance_m,
    }
}
