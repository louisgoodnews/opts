//! A placed spline of a map tile (`[spline]`, `[spline_h]`) as a plain record (M-0177 S6).

/// One spline placed on a map tile, with its position and its `.sli` profile name.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapSplineInstanceRecord {
    /// Spline placement flag.
    pub flag: i32,
    /// Relative path to the `.sli` profile file, as written.
    pub sli_file: String,
    /// Unique spline identifier code.
    pub id_code: u64,
    /// Connected element identifier 1 (or 0 if unconnected).
    pub conn_id_1: u64,
    /// Connected element identifier 2 (or 0 if unconnected).
    pub conn_id_2: u64,
    /// Position in metres: X = easting, Y = northing, Z = elevation.
    pub position: [f32; 3],
    /// Heading (yaw) in degrees around the vertical axis.
    pub heading_deg: f32,
    /// Segment arc length in metres.
    pub length_m: f32,
    /// Curvature radius in metres (0 for a straight segment).
    pub radius_m: f32,
    /// Longitudinal gradient at the start, as a slope ratio.
    pub gradient_start: f32,
    /// Longitudinal gradient at the end, as a slope ratio.
    pub gradient_end: f32,
    /// Whether the spline includes an explicit height profile (`[spline_h]`).
    pub has_height_profile: bool,
    /// Whether the profile is mirrored across the spline axis.
    pub mirrored: bool,
    /// Additional raw parameters preserved from the block, in file order.
    pub raw_params: Vec<String>,
}
