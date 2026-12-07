//! Human profile values (`.hum`): stature, seat height, joint pivots, gait and voice of one
//! character. Plain values, copied field by field from the parser; the parser's grammar stays in
//! `opts-omsi`. Points are arrays in the character's frame (x lateral, y longitudinal, z
//! vertical; the origin on the ground between the feet). The engine mirrors the right side across
//! `x = 0` for the left side.

/// Distance from the crown of the head to the eyes in metres (`ego-perspective.md`).
pub const EYE_BELOW_CROWN_M: f32 = 0.11;

/// Joint pivots from `[links]`, right side (the left side mirrors across `x = 0`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HumanLinksRecord {
    /// Right hip `[x, y, z]`.
    pub hip: [f32; 3],
    /// Right knee `[x, y, z]`.
    pub knee: [f32; 3],
    /// Waist on the midline `[y, z]`.
    pub waist: [f32; 2],
    /// Right shoulder `[x, y, z]`.
    pub shoulder: [f32; 3],
    /// Right elbow `[x, y, z]`.
    pub elbow: [f32; 3],
    /// Neck base on the midline `[y, z]`.
    pub neck: [f32; 2],
    /// Right wrist `[x, y, z]`.
    pub hand: [f32; 3],
    /// Right fingertip `[x, y, z]`.
    pub finger: [f32; 3],
}

/// Gait parameters from `[walk_param]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WalkParamsRecord {
    /// Stride length of a full double step in metres (`schrittweite`).
    pub stride_m: f32,
    /// Resting outward flare of the upper arm in degrees (`upper_arm_beta`).
    pub upper_arm_beta_deg: f32,
    /// Arm swing multiplier (`armschwing`).
    pub arm_swing: f32,
    /// Hip lateral oscillation multiplier (`walk_huefte`).
    pub hip_sway: f32,
    /// Waist lateral sway multiplier (`anim_walk_taille`).
    pub waist_sway: f32,
}

/// A `.hum` profile.
#[derive(Debug, Clone, PartialEq)]
pub struct HumanProfileRecord {
    /// Model manifest path, relative to the `.hum` file's directory (`[model]`).
    pub model: String,
    /// Seated hip height above the floor in metres (`[seatheight]`).
    pub seat_height_m: f32,
    /// Lateral distance between the feet in metres (`[humangeom]` line 1).
    pub feet_dist_m: f32,
    /// Standing stature in metres (`[humangeom]` line 2).
    pub height_m: f32,
    /// Joint pivots (`[links]`).
    pub links: HumanLinksRecord,
    /// Gait parameters (`[walk_param]`).
    pub walk: WalkParamsRecord,
    /// Voice profile id such as `M1`, `W2`, `D1` (`[voice]`).
    pub voice: String,
    /// Body mass in tonnes (`[mass]`).
    pub mass_tonnes: f32,
    /// Age in years, if declared (`[age]`).
    pub age_years: Option<u32>,
}
