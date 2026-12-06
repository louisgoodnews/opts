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

impl MapSplineInstanceRecord {
    /// The explicit total height change of a `[spline_h]` record (parameter 13), when it has one
    /// that is not zero. Same rule as the parser's `MapSplineInstance::explicit_rise`.
    #[must_use]
    pub fn explicit_rise(&self) -> Option<f32> {
        self.raw_params
            .get(2)
            .and_then(|v| v.trim().parse::<f32>().ok())
            .filter(|h| self.has_height_profile && h.abs() > 1e-6)
    }

    /// Height of the centre line above the spline's start after `s` metres. Same formula as the
    /// parser's `MapSplineInstance::height_offset` (both call `opts_types::spline_height_offset`).
    #[must_use]
    pub fn height_offset(&self, s: f32) -> f32 {
        opts_types::spline_height_offset(
            f64::from(self.gradient_start),
            f64::from(self.gradient_end),
            self.explicit_rise().map(f64::from),
            f64::from(s),
            f64::from(self.length_m.max(0.01)),
        ) as f32
    }
}

/// The border fit of [`opts_types::TileGrid::measure`]: the same values as the parser's
/// `MapSplineInstance` impl (`conn_id_2` continues the spline, `position` is its start).
impl opts_types::BorderSpline for MapSplineInstanceRecord {
    fn id_code(&self) -> u64 {
        self.id_code
    }
    fn next_id_code(&self) -> u64 {
        self.conn_id_2
    }
    fn start(&self) -> (f64, f64) {
        (f64::from(self.position[0]), f64::from(self.position[1]))
    }
    fn heading_deg(&self) -> f64 {
        f64::from(self.heading_deg)
    }
    fn length_m(&self) -> f64 {
        f64::from(self.length_m)
    }
    fn radius_m(&self) -> f64 {
        f64::from(self.radius_m)
    }
}
