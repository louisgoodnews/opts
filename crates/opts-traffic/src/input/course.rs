//! The stations of a timetable trip and the links and track entries the course is built from.

/// A station of a trip: its stop ID and whether the trip's record for it is a legacy one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StationStop {
    /// The stop ID of the station.
    pub id: u32,
    /// `true` for a legacy `[station]` record (the trip then follows its track file).
    pub legacy: bool,
}

/// A trip as the course needs it: its name (the track file of a legacy trip) and its stations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TripInput {
    /// The trip's name.
    pub name: String,
    /// The stations in running order.
    pub stations: Vec<StationStop>,
}

/// One `[StnLink_entry]`: the element ID, the direction value and the path number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkEntry {
    /// The element's ID code.
    pub id: u32,
    /// The direction value (`1` is travel against the path).
    pub b: i32,
    /// The path number.
    pub c: i32,
}

/// The station link between two stops: its endpoints and its entries in stored order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkInput {
    /// The stop the link is stored from.
    pub from_id: u32,
    /// The stop the link is stored to.
    pub to_id: u32,
    /// The entries in stored order.
    pub entries: Vec<LinkEntry>,
}

/// One `[track_entry]` of a legacy track file: the element ID and five values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackEntry {
    /// The element's ID code.
    pub id: u32,
    /// The five values after the ID (the first is the direction, the second the path number).
    pub values: [f32; 5],
}

/// The lookups a trip's course needs from the timetable files.
pub trait TripTables {
    /// The entries of the track file `name`; `None` when the file is unknown.
    fn track(&self, name: &str) -> Option<Vec<TrackEntry>>;
    /// The station link between stops `from` and `to`, in either stored direction.
    fn link(&self, from: u32, to: u32) -> Option<LinkInput>;
}
