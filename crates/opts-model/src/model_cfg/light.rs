//! Lights of a vehicle model: interior lights, spotlights and the `[light_enh]` light effects.

/// Interior light source (`[interiorlight]`).
#[derive(Debug, Clone, PartialEq)]
pub struct InteriorLightRecord {
    /// Script variable controlling the illumination state.
    pub variable: String,
    /// Effective illumination range in metres.
    pub range: f32,
    /// Colour in RGB (0-255).
    pub color_rgb: [u8; 3],
    /// Position in vehicle space.
    pub pos: [f32; 3],
}

/// Focused exterior spotlight or headlight (`[spotlight]`).
#[derive(Debug, Clone, PartialEq)]
pub struct SpotlightRecord {
    /// Position of the emitter in local space.
    pub pos: [f32; 3],
    /// Direction vector of the beam.
    pub dir: [f32; 3],
    /// Colour in RGB (0-255).
    pub color_rgb: [u8; 3],
    /// Maximum projection range in metres.
    pub range: f32,
    /// Inner cone angle in degrees.
    pub inner_cone: f32,
    /// Outer cone angle in degrees.
    pub outer_cone: f32,
}

/// A light effect (`[light_enh]`, `[light_enh_2]`) of a vehicle model.
///
/// Opaque for now: it carries the raw fields of the scenery light the parser reads, as plain
/// values. M-0177 S4 replaces this record with the native scenery light type; until then it is
/// not interpreted here.
#[derive(Debug, Clone, PartialEq)]
pub struct LightEffectRecord {
    /// Position in model space.
    pub position: [f32; 3],
    /// Beam direction (zero for omni lights).
    pub direction: [f32; 3],
    /// Colour components as written.
    pub color: [f32; 3],
    /// Light size in metres.
    pub size_m: f32,
    /// Script variable driving the light.
    pub variable: String,
    /// Scaling of the variable value.
    pub factor: f32,
    /// Whether the light is omnidirectional.
    pub omni: bool,
    /// Inner cone angle in degrees.
    pub cone_inner_deg: f32,
    /// Outer cone angle in degrees.
    pub cone_outer_deg: f32,
    /// Fade time constant in seconds.
    pub time_const_s: f32,
    /// Whether the cone is drawn volumetrically.
    pub volumetric_cone: bool,
    /// Bitmap name, empty when none is given.
    pub bitmap: String,
    /// Index of the mesh within its LOD group the effect follows, when recorded.
    pub after_mesh: Option<usize>,
    /// Threshold of the LOD group the effect is in, when recorded.
    pub lod_threshold: Option<f32>,
}
