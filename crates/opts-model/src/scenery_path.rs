//! The traffic lanes and spline arms of a scenery object (`[path]`, `[splinehelper]`): the
//! values the crossing bend reads (start, heading, curve and gradients) and the rest of each
//! entry, free of OMSI's keyword grammar.

/// One traffic path lane of a scenery object (`[path]`, `[path_2]`), in object-local metres.
#[derive(Debug, Clone, PartialEq)]
pub struct ScenePathRecord {
    /// Start position in object-local coordinates.
    pub start: [f32; 3],
    /// Initial heading in degrees.
    pub heading_deg: f32,
    /// Curve radius in metres (large negative values indicate a straight segment).
    pub radius_m: f32,
    /// Arc length in metres.
    pub length_m: f32,
    /// Starting gradient (rise per metre).
    pub slope_start: f32,
    /// Ending gradient (rise per metre).
    pub slope_end: f32,
    /// Path traffic type: 0 = road vehicles, 1 = pedestrians, 2 = rail.
    pub path_type: u32,
    /// Lane width in metres.
    pub width_m: f32,
    /// Allowed travel direction: 0 = forward only, 1 = reverse only, 2 = bidirectional.
    pub direction: u32,
    /// Extra flag or subtype.
    pub extra: Option<u32>,
    /// Index of the traffic light controlling this path (`[use_traffic_light]`), when set.
    pub traffic_light_index: Option<usize>,
    /// Distance in metres before the path at which vehicles evaluate the traffic light.
    pub approach_distance_m: Option<f32>,
    /// The rail switch position in which this path is passable, when the path has one.
    pub switch_position: Option<u32>,
}

/// One spline junction arm of a scenery object (`[splinehelper]`).
#[derive(Debug, Clone, PartialEq)]
pub struct SplineHelperRecord {
    /// Spline profile file name (`.sli`).
    pub profile_file: String,
    /// Position in object-local metres.
    pub position: [f32; 3],
    /// Rotation in degrees.
    pub rotation_deg: f32,
    /// Additional numeric parameters, in file order.
    pub extra: Vec<f32>,
}
