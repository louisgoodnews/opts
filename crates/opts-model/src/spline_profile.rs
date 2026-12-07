//! The parts of a spline profile record (M-0177 S4b): height strips, graphical profile ribbons,
//! traffic paths and rail geometry, as plain values copied from the `.sli` parser.

/// Terrain height deformation strip (`[heightprofile]`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SplineHeightProfileRecord {
    /// Starting X coordinate (left edge) relative to the spline centre, in metres.
    pub x_start: f32,
    /// Ending X coordinate (right edge) relative to the spline centre, in metres.
    pub x_end: f32,
    /// Starting elevation above the spline origin, in metres.
    pub z_start: f32,
    /// Ending elevation above the spline origin, in metres.
    pub z_end: f32,
}

/// One point of a graphical profile polyline (`[profilepnt]`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SplineProfilePointRecord {
    /// Lateral offset across the profile, in metres (positive = right).
    pub x: f32,
    /// Vertical height offset, in metres.
    pub z: f32,
    /// Horizontal texture U coordinate.
    pub u: f32,
    /// Texture V gradient per longitudinal metre.
    pub v_slope: f32,
}

/// A graphical profile ribbon extruded along the spline (`[profile]`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SplineGraphicalProfileRecord {
    /// Index (0-based) of the texture in the spline's texture list.
    pub texture_index: usize,
    /// Cross-section vertices, from left to right.
    pub points: Vec<SplineProfilePointRecord>,
}

/// A traffic, pedestrian or rail lane along the spline (`[path]`, `[path_2]`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SplinePathRecord {
    /// Traffic type: 0 = road vehicles, 1 = pedestrians, 2 = rail.
    pub path_type: u32,
    /// Lateral offset from the centre line, in metres (positive = right).
    pub offset_x: f32,
    /// Vertical offset above the spline datum, in metres.
    pub offset_z: f32,
    /// Evading lane width, in metres.
    pub width: f32,
    /// Allowed direction: 0 = forward, 1 = reverse, 2 = bidirectional.
    pub direction: u32,
    /// The extra flag of `[path_2]`, when the path has one.
    pub extra: Option<u32>,
}

impl SplinePathRecord {
    /// Kind of lane, the same rule as the parser's `SplinePath::kind` (both call
    /// `opts_types::lane_kind`); `profile_name` is the `.sli` file name (any case).
    #[must_use]
    pub fn kind(&self, profile_name: &str) -> opts_types::LaneKind {
        opts_types::lane_kind(self.path_type, self.width, profile_name)
    }
}

/// Rail geometry and track irregularity parameters (`[rail_enh]`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SplineRailEnhRecord {
    /// Length of the individual track rails, in metres.
    pub rail_length: f32,
    /// Rail joint style: 0 = clean, 1 = rough.
    pub joints: u32,
    /// Horizontal reference wavelength, in metres.
    pub wavelength: f32,
    /// Maximum horizontal amplitude, in metres.
    pub amplitude: f32,
    /// Horizontal exponent power.
    pub power: f32,
    /// Vertical reference wavelength, in metres.
    pub wavelength_z: f32,
    /// Maximum vertical amplitude, in metres.
    pub amplitude_z: f32,
    /// Vertical exponent power.
    pub power_z: f32,
}
