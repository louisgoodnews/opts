//! Path and traffic-light records of the `.sli` profiles and `.sco` objects.

use glam::Vec3;

/// A `[path]` record of a `.sli` spline profile (lateral offset, width, direction).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplinePathInput {
    /// The path type number (see the lane kinds).
    pub path_type: u32,
    /// Lateral offset from the centre line in metres.
    pub offset_x: f32,
    /// Vertical offset from the centre line in metres.
    pub offset_z: f32,
    /// Width of the lane in metres.
    pub width: f32,
    /// The direction number of the lane.
    pub direction: u32,
}

/// A `[path]` record of a `.sco` scenery object (object-local start, heading and length).
#[derive(Debug, Clone, PartialEq)]
pub struct ScoPathInput {
    /// Start of the path in object-local coordinates (`z` is the height).
    pub start: Vec3,
    /// Heading of the path at its start in degrees.
    pub heading_deg: f32,
    /// Radius in metres (a straight path has a very large value).
    pub radius_m: f32,
    /// Length in metres.
    pub length_m: f32,
    /// Slope at the start of the path.
    pub slope_start: f32,
    /// Slope at the end of the path.
    pub slope_end: f32,
    /// The path type number (see the lane kinds).
    pub path_type: u32,
    /// Width of the lane in metres.
    pub width_m: f32,
    /// The direction number of the lane.
    pub direction: u32,
    /// The extra value that selects a blinker (`0`, `2` or `3`), when written.
    pub extra: Option<u32>,
    /// Index of the traffic light program the path obeys, when it has one.
    pub traffic_light_index: Option<usize>,
}

/// A traffic-light group of a `.sco` object: its cycle and the programs it can run.
#[derive(Debug, Clone, PartialEq)]
pub struct LightGroupInput {
    /// The period of the group in seconds (the longest program, at least the cycle time).
    pub period_sec: f32,
    /// The programs of the group, in declaration order.
    pub programs: Vec<LightProgramInput>,
}

/// One light program: its phases and the distance at which it starts to react.
#[derive(Debug, Clone, PartialEq)]
pub struct LightProgramInput {
    /// The phases in running order.
    pub phases: Vec<LightPhaseInput>,
    /// Approach distance in metres, when the program states one.
    pub approach_distance_m: Option<f32>,
}

/// One phase of a light program: the aspects it shows and how long it lasts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightPhaseInput {
    /// The state number of the phase.
    pub state: u32,
    /// Duration of the phase in seconds.
    pub duration_sec: f32,
}
