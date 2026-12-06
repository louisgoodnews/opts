//! Lights of a vehicle model: interior lights, spotlights and the `[light_enh]` light effects.

use crate::scenery_light::SceneryLightRecord;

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

/// A light effect (`[light_enh]`, `[light_enh_2]`) of a vehicle model: the native scenery light.
///
/// Kept as an alias so the vehicle consumers keep their name; M-0177 S4a replaced the opaque
/// record with [`SceneryLightRecord`], whose fields are the same.
pub type LightEffectRecord = SceneryLightRecord;
