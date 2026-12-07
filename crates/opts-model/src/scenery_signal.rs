//! Traffic-light groups of a scenery object, as the scan records them: the phases of each signal
//! program and the period every program of a group runs on. Plain values, free of OMSI's grammar.

/// One signal phase: its state code and how long it lasts.
#[derive(Debug, Clone, PartialEq)]
pub struct TrafficPhaseRecord {
    /// Signal phase state code (e.g. 0 = red, 6 = green, 9 = yellow).
    pub state: u32,
    /// Phase duration in seconds.
    pub duration_sec: f32,
}

/// One named signal program of a group.
#[derive(Debug, Clone, PartialEq)]
pub struct TrafficProgramRecord {
    /// Program name (e.g. "Main").
    pub name: String,
    /// Sequential phase timing entries (a repeating cycle).
    pub phases: Vec<TrafficPhaseRecord>,
    /// `[approachdist]` of the program, when set.
    pub approach_distance_m: Option<f32>,
}

/// A traffic-light group: its cycle time, the period its programs share, and its programs.
#[derive(Debug, Clone, PartialEq)]
pub struct TrafficLightGroupRecord {
    /// Cycle time in seconds, as the file states it.
    pub cycle_time_sec: f32,
    /// The period every program of the group runs on, in seconds (the parser's `period_sec`,
    /// copied, not re-derived).
    pub period_sec: f32,
    /// The programs of the group, in declaration order.
    pub programs: Vec<TrafficProgramRecord>,
}
