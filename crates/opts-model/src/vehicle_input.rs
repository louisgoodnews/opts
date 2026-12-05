//! The plain vehicle inputs of the simulation (M-0178 S2): the values `opts-sim` reads from a
//! vehicle, as plain data, with no OMSI type in them.
//!
//! The importer fills them from the parser's manifest (`opts-importer`), so the numbers are the
//! parser's own. Every field is a value the simulation reads; the rest of a manifest stays out.

/// One wheel axle as the simulation reads it. One entry per `[newachse]` block of the manifest.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AxleInput {
    /// Longitudinal position along the vehicle's Y axis (m).
    pub longitudinal_m: f32,
    /// Maximum wheel track width (m), when declared.
    pub max_width_m: Option<f32>,
    /// Minimum wheel track width (m), when declared.
    pub min_width_m: Option<f32>,
    /// Wheel outer diameter (m), when declared.
    pub wheel_diameter_m: Option<f32>,
    /// Suspension spring stiffness rate, when declared.
    pub spring_rate: Option<f32>,
    /// Maximum suspension travel force, when declared.
    pub max_force: Option<f32>,
    /// Shock absorber damping coefficient, when declared.
    pub damping: Option<f32>,
    /// Whether the axle receives engine powertrain torque.
    pub is_driven: bool,
}

/// The vehicle values the simulation reads from a bus manifest.
///
/// The singular fields hold the value the parser keeps (the last well-formed block of the
/// keyword); the lists hold every entry the parser collected, in file order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct VehicleInput {
    /// Curb mass (tonnes), when declared.
    pub mass_tonnes: Option<f32>,
    /// Primary bounding box as `(extents, centre offset)` in the vehicle frame (x lateral,
    /// y longitudinal, z up). The extents are full sizes, not half extents.
    pub bounding_box: Option<([f32; 3], [f32; 3])>,
    /// Wheel axles, in the order their `[newachse]` blocks appear.
    pub axles: Vec<AxleInput>,
    /// Height of the centre of gravity (m), when declared.
    pub centre_of_gravity_height: Option<f32>,
    /// Moments of inertia about x (lateral), y (longitudinal) and z (vertical) (t·m²).
    pub inertia_t_m2: Option<[f32; 3]>,
    /// Constant rolling resistance force (N), when declared.
    pub roll_resistance_n: Option<f32>,
    /// OMSI bytecode script files (`.osc`), in file order.
    pub scripts: Vec<String>,
    /// Float variable definition files, in file order.
    pub varnamelists: Vec<String>,
    /// String variable definition files, in file order.
    pub stringvarnamelists: Vec<String>,
    /// Constant parameter files, in file order.
    pub constfiles: Vec<String>,
}
