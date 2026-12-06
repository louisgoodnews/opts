//! The light effect record: one `[light_enh]` or `[light_enh_2]` block, as plain values (M-0177
//! S4a). A scenery object and a vehicle model carry the same kind of light, so both hold this type.

/// One light effect: a glow sprite, optionally with a light cone, driven by a script variable.
///
/// The values are the parser's, copied field by field; positions and directions are in the
/// owner's local metres (`[f32; 3]`, R10).
#[derive(Debug, Clone, PartialEq)]
pub struct SceneryLightRecord {
    /// Position in object-local metres.
    pub position: [f32; 3],
    /// Direction the light shines to (unit or zero; `[light_enh]` has none).
    pub direction: [f32; 3],
    /// Colour, 0-255 per channel.
    pub color: [f32; 3],
    /// Size of the effect in metres.
    pub size_m: f32,
    /// Brightness variable: `0` dark, `1` normal, `2` double. Empty means always `1`.
    pub variable: String,
    /// Multiplier on the variable.
    pub factor: f32,
    /// `true` for omnidirectional lights (`[light_enh]` is always omnidirectional).
    pub omni: bool,
    /// Angle of full brightness around `direction`, in degrees.
    pub cone_inner_deg: f32,
    /// Angle at which the light becomes visible, in degrees.
    pub cone_outer_deg: f32,
    /// Seconds to reach 63 % brightness (0 = immediate).
    pub time_const_s: f32,
    /// Whether the light also draws a volumetric light cone (not for omnidirectional lights).
    pub volumetric_cone: bool,
    /// Effect texture; empty for the default.
    pub bitmap: String,
    /// Index of the mesh declared before the light (`None` when it precedes every mesh).
    pub after_mesh: Option<usize>,
    /// `[LOD]` threshold in force where the light is declared.
    pub lod_threshold: Option<f32>,
}
