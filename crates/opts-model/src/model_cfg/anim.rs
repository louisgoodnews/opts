//! Variable-driven animations of a vehicle model (`[newanim]`).

/// A variable-driven transform: the driving variable and its factor.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimActionRecord {
    /// Script variable that drives the transform.
    pub variable: String,
    /// Multiplier applied to the variable value.
    pub factor: f32,
}

/// Animation definition of a mesh (`[newanim]`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelAnimRecord {
    /// Translation offset of the pivot origin in local mesh space, when set.
    pub origin_trans: Option<[f32; 3]>,
    /// Rotation angles of the pivot origin in degrees (X, Y, Z).
    pub origin_rot: [f32; 3],
    /// Whether the origin is taken from the mesh pivot.
    pub origin_from_mesh: bool,
    /// Variable-driven rotation, when present.
    pub anim_rot: Option<AnimActionRecord>,
    /// Variable-driven translation, when present.
    pub anim_trans: Option<AnimActionRecord>,
    /// Delay parameter for motion smoothing.
    pub delay: Option<f32>,
    /// Maximum animation speed.
    pub maxspeed: Option<f32>,
    /// Animation start offset.
    pub offset: Option<f32>,
    /// General driving variable (`anim_val`).
    pub anim_val: Option<String>,
    /// Maximum value of the driving variable (`anim_maxval`).
    pub anim_maxval: Option<f32>,
    /// Sub-properties that were not understood, kept as written.
    pub unknown_properties: Vec<(String, Vec<String>)>,
}

impl ModelAnimRecord {
    /// Whether the animation has a rotation action.
    #[must_use]
    pub fn is_rotation(&self) -> bool {
        self.anim_rot.is_some()
    }

    /// Whether the animation has a translation action.
    #[must_use]
    pub fn is_translation(&self) -> bool {
        self.anim_trans.is_some()
    }

    /// The primary driving variable, if any (rotation, then translation, then `anim_val`).
    #[must_use]
    pub fn driver_variable(&self) -> Option<&str> {
        if let Some(rot) = &self.anim_rot {
            Some(&rot.variable)
        } else if let Some(trans) = &self.anim_trans {
            Some(&trans.variable)
        } else {
            self.anim_val.as_deref()
        }
    }
}
