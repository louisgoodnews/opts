//! The spline record: a spline cross-section profile (`.sli`) as plain values (M-0177 S4b).

use crate::spline_profile::{
    SplineGraphicalProfileRecord, SplineHeightProfileRecord, SplinePathRecord, SplineRailEnhRecord,
};

/// A spline cross-section profile as the scan sees it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SplineRecord {
    /// Preloaded texture file names, in file order (empty names kept as the file has them).
    pub textures: Vec<String>,
    /// Subdivision unit segment length, in metres.
    pub length: Option<f32>,
    /// Half-width of the superelevated banking zone, in metres.
    pub half_cant_width: Option<f32>,
    /// Whether the texture V coordinate scales by segment length rather than profile slope.
    pub scale_tex_by_length: bool,
    /// Render pass designation (for example `"4"` or `"presurface"`), as written.
    pub render_type: Option<String>,
    /// Whether the spline is only visible in the map editor.
    pub only_editor: bool,
    /// Terrain height strips, in file order.
    pub height_profiles: Vec<SplineHeightProfileRecord>,
    /// Graphical ribbon profiles, in file order.
    pub graphical_profiles: Vec<SplineGraphicalProfileRecord>,
    /// Traffic, pedestrian and rail lanes, in file order.
    pub paths: Vec<SplinePathRecord>,
    /// Rail geometry parameters, when the spline has `[rail_enh]`.
    pub rail_enh: Option<SplineRailEnhRecord>,
}
