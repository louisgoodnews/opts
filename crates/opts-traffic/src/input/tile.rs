//! The placed splines, scenery objects and traffic rules of one map tile.

use glam::Vec3;

/// The parts of a map tile the lane builder reads, in file order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TileInput {
    /// Placed splines.
    pub splines: Vec<SplineInput>,
    /// Placed scenery objects.
    pub objects: Vec<ObjectInput>,
    /// The `[rule]` records of the tile.
    pub rules: Vec<RuleInput>,
}

/// A placed spline: its `.sli` profile and its centre line.
#[derive(Debug, Clone, PartialEq)]
pub struct SplineInput {
    /// Name of the `.sli` profile file.
    pub sli_file: String,
    /// The spline's ID code.
    pub id_code: u64,
    /// Position of the spline's start in tile coordinates (`z` is its height).
    pub position: Vec3,
    /// Heading of the spline's start in degrees.
    pub heading_deg: f32,
    /// Length of the centre line in metres.
    pub length_m: f32,
    /// Radius of the centre line in metres (`0` for a straight spline).
    pub radius_m: f32,
    /// Gradient at the start of the spline.
    pub gradient_start: f32,
    /// Gradient at the end of the spline.
    pub gradient_end: f32,
    /// Whether the spline is mirrored (its lanes then run on the other side).
    pub mirrored: bool,
    /// The explicit rise of the height profile in metres, when the spline has one.
    pub rise: Option<f32>,
}

/// A placed scenery object: its `.sco` file and its pose.
#[derive(Debug, Clone, PartialEq)]
pub struct ObjectInput {
    /// Name of the `.sco` file.
    pub sco_file: String,
    /// The object's ID code.
    pub id_code: u64,
    /// Position of the object's origin in tile coordinates.
    pub position: Vec3,
    /// Heading of the object in degrees.
    pub heading_deg: f32,
}

/// The element a traffic rule is attached to (its index in the tile and its ID code).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleOwner {
    /// A spline, by its index in [`TileInput::splines`].
    Spline {
        /// Index in [`TileInput::splines`].
        index: usize,
        /// The spline's ID code.
        id_code: u64,
    },
    /// A scenery object, by its index in [`TileInput::objects`].
    Object {
        /// Index in [`TileInput::objects`].
        index: usize,
        /// The object's ID code.
        id_code: u64,
    },
}

/// The kinds of traffic rule the lane builder acts on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleKind {
    /// Traffic density of one group (the flag names the group).
    TrafficDensity,
    /// Speed limit in km/h.
    SpeedLimit,
    /// Priority of the path.
    Priority,
    /// Trucks may use the path.
    Trucks,
    /// Overtaking is prohibited on the path.
    OvertakingProhibited,
    /// Buses may use the path.
    Bus,
    /// Cars may not use the path.
    NoCars,
}

/// A `[rule]` record: what it addresses and what it sets.
#[derive(Debug, Clone, PartialEq)]
pub struct RuleInput {
    /// The element the rule belongs to (`None` when its owner is not known).
    pub owner: Option<RuleOwner>,
    /// Index of the addressed path within the owner.
    pub path_index: usize,
    /// The kind of the rule (`None` for kinds the lane builder does not read).
    pub kind: Option<RuleKind>,
    /// The rule's value as written.
    pub value: f32,
    /// The rule's flag as written (the density group for a density rule).
    pub flag: u32,
}
