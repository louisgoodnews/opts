//! The spline attachments and attached objects of a map tile (`[splineAttachement*]`,
//! `[attachObj]`, M-0177 S6b3), as plain values copied from the parser.

/// The repeater link of a spline attachment: the master tile and the first instance.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RepeaterLinkRecord {
    /// Master tile number.
    pub master_tile: i64,
    /// Index of the first repeated instance.
    pub first_instance: u32,
}

/// An object attached along a spline (`[splineAttachement]`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapSplineAttachmentRecord {
    /// Relative path to the `.sco` file, as written.
    pub sco_file: String,
    /// Unique attachment identifier code.
    pub id_code: u64,
    /// Index of the carrier spline in the tile's splines.
    pub spline_index: usize,
    /// Lateral offset in metres.
    pub lateral_m: f32,
    /// Height offset in metres.
    pub height_m: f32,
    /// Distance along the spline in metres.
    pub distance_m: f32,
    /// Heading in degrees.
    pub heading_deg: f32,
    /// Parser field 8, kept as written.
    pub field8: f32,
    /// Parser field 9, kept as written.
    pub field9: f32,
    /// Spacing of repeated instances in metres.
    pub spacing_m: f32,
    /// Range of the repeated run in metres.
    pub range_m: f32,
    /// Parser field 12, kept as written.
    pub field12: f32,
    /// The repeater link, for `[splineAttachement_repeater]`.
    pub repeater: Option<RepeaterLinkRecord>,
    /// Per-instance string variables, in file order.
    pub string_vars: Vec<String>,
}

/// An object placed on an attachment point of another object (`[attachObj]`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapAttachedObjectRecord {
    /// Placement flag.
    pub flag: i32,
    /// Relative path to the `.sco` file, as written.
    pub sco_file: String,
    /// Unique object identifier code.
    pub id_code: u64,
    /// ID code of the parent object.
    pub parent_id: u64,
    /// Index of the attachment in the tile's spline attachments.
    pub attachment: usize,
    /// Heading in degrees.
    pub heading_deg: f32,
    /// Pitch angle in degrees, when the file gives one.
    pub pitch_deg: Option<f32>,
    /// Roll angle in degrees, when the file gives one.
    pub roll_deg: Option<f32>,
    /// Per-instance string variables, in file order.
    pub string_vars: Vec<String>,
}
