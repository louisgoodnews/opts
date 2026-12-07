//! Timetable records of a map's `TTData` folder: the stop list entry and the schedule of one run,
//! the native form of the parser's `TtBusStop` and `ActiveSchedule` (S12). The tree of the whole
//! `Timetables` folder is not here yet; see the S12 entry of M-0177.

/// One entry of `Busstops.cfg`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TtBusStop {
    /// Stop name, as the hof's stop idents spell it (empty for an unnamed platform).
    pub name: String,
    /// Second value of the record (a stop group or area number).
    pub group: i32,
    /// Station id, the number a trip file's `[station_typ2]` names.
    pub id: u32,
    /// Standing time at the stop (s).
    pub dwell_s: f32,
    /// Fifth value.
    pub flag: i32,
    /// Sixth value: a `Chrono.cfg` path in one record, empty otherwise.
    pub chrono: String,
}

/// One stop of a scheduled run, with its times as seconds of the day.
#[derive(Debug, Clone, PartialEq)]
pub struct ScheduledStop {
    /// Station id.
    pub station_id: u32,
    /// Name from `Busstops.cfg` (empty when the id is not in the list).
    pub name: String,
    /// Scheduled arrival (s after midnight; may exceed 86,400 for runs past midnight).
    pub arrival_s: f32,
    /// Scheduled departure (s after midnight).
    pub departure_s: f32,
    /// Distance along the run from its first stop (m), when `StnLinks.cfg` has a link for every
    /// pair of stations of the trip.
    pub distance_m: Option<f32>,
}

/// The schedule of one run of a tour: what `GetTT*` answer for a scheduled vehicle.
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveSchedule {
    /// Line file stem the tour is in.
    pub line_file: String,
    /// Tour name.
    pub tour: String,
    /// Trip file stem.
    pub trip: String,
    /// Destination text of the trip.
    pub title: String,
    /// Line text of the trip.
    pub line: String,
    /// Start of the run (s after midnight).
    pub start_s: f32,
    /// The stops in running order.
    pub stops: Vec<ScheduledStop>,
}
