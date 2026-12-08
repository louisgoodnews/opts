//! The `TTData` folder of a map as records: the line files with their tours, the trip files, the
//! track files, the stop list and the station links. The native form of the parser's `Timetables`
//! tree (S12); the copy is in `opts-importer` (`route/timetable_tree.rs`). The lookup indexes of
//! the parser are not here: a consumer rebuilds them from these lists.

use std::collections::BTreeMap;

use crate::route_timetable::TtBusStop;

/// One run of a tour: a trip, its timing profile and the minute of the day it starts.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TtTourTrip {
    /// Trip file name without extension.
    pub trip: String,
    /// Index of the timing profile in the trip file (0-based).
    pub profile: usize,
    /// Start of the trip (minutes after midnight).
    pub start_min: f32,
}

/// A tour: a named sequence of trips for one vehicle.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TtTour {
    /// Tour name.
    pub name: String,
    /// Second value: the vehicle group the tour is for.
    pub vehicle_group: String,
    /// Third value.
    pub number: i32,
    /// The runs in the order of the file.
    pub trips: Vec<TtTourTrip>,
}

/// A line file: tours of one line (or group of lines).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TtLine {
    /// `[priority]`.
    pub priority: i32,
    /// `[userallowed]` present.
    pub user_allowed: bool,
    /// The tours.
    pub tours: Vec<TtTour>,
}

/// One station of a trip.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TtStation {
    /// Station id (a `Busstops.cfg` stop for `[station_typ2]`).
    pub id: u32,
    /// Name of a legacy `[station]` record, empty for `[station_typ2]`.
    pub name: String,
    /// A legacy `[station]` record: its id is not in `Busstops.cfg`.
    pub legacy: bool,
}

/// A timing profile of a trip: manual arrival and departure offsets per station index.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TtProfile {
    /// Profile name.
    pub name: String,
    /// Second value of the record: the running time of the trip in minutes.
    pub total_min: f32,
    /// Arrival offsets after the trip's start, minutes, by station index.
    pub arrival_min: BTreeMap<usize, f32>,
    /// Departure offsets after the trip's start, minutes, by station index.
    pub departure_min: BTreeMap<usize, f32>,
    /// `[profile_otherstopping]`: a number per station index.
    pub other_stopping: BTreeMap<usize, f32>,
}

/// A trip file: a run over a list of stations with one or more timing profiles.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TtTrip {
    /// Trip file name (the record's name, not lower-cased).
    pub name: String,
    /// Destination text.
    pub title: String,
    /// Line text.
    pub line: String,
    /// The stations in running order.
    pub stations: Vec<TtStation>,
    /// The timing profiles.
    pub profiles: Vec<TtProfile>,
}

/// One piece of path of a station link (seven values).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StnLinkEntry {
    /// First value.
    pub id: u32,
    /// Second value.
    pub b: i32,
    /// Third value.
    pub c: i32,
    /// Length of the piece (m).
    pub length_m: f32,
    /// Fifth value.
    pub d: i32,
    /// Sixth value.
    pub e: i32,
    /// Seventh value.
    pub f: i32,
}

/// A link between two stations of `StnLinks.cfg`, with its pieces of path.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StnLink {
    /// Name of the first station.
    pub from_name: String,
    /// Name of the second station.
    pub to_name: String,
    /// Length of the link (m).
    pub length_m: f32,
    /// Id of the first station.
    pub from_id: u32,
    /// Id of the second station.
    pub to_id: u32,
    /// Fifth-value position of the first station.
    pub from_a: f32,
    /// Fifth-value position of the second station.
    pub to_a: f32,
    /// Sixth-value position of the first station.
    pub from_b: f32,
    /// Sixth-value position of the second station.
    pub to_b: f32,
    /// Eighth value.
    pub flag: i32,
    /// Ninth value: the index of the last entry.
    pub last_entry: i32,
    /// The pieces of path.
    pub entries: Vec<StnLinkEntry>,
}

/// One entry of a `.ttr` track file (`[track_entry]`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TtTrackEntry {
    /// First value.
    pub id: u32,
    /// Second to sixth values.
    pub values: [f32; 5],
}

/// Everything a map's `TTData` folder holds that buses use.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Timetables {
    /// `Busstops.cfg`, in file order.
    pub stops: Vec<TtBusStop>,
    /// `(file stem, line file)` in name order.
    pub lines: Vec<(String, TtLine)>,
    /// `(lower-case stem, trip file)` in name order.
    pub trips: Vec<(String, TtTrip)>,
    /// `(lower-case stem, track entries)` in name order.
    pub tracks: Vec<(String, Vec<TtTrackEntry>)>,
    /// `StnLinks.cfg`, in file order.
    pub links: Vec<StnLink>,
}
