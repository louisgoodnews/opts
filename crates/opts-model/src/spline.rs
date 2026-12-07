//! The spline record: a spline cross-section profile (`.sli`) as plain values (M-0177 S4b).

use crate::spline_profile::{
    SplineGraphicalProfileRecord, SplineHeightProfileRecord, SplinePathRecord, SplineRailEnhRecord,
};

/// A spline cross-section profile as the scan sees it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SplineRecord {
    /// Preloaded textures, in file order (empty names kept as the file has them).
    pub textures: Vec<SplineTextureRecord>,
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
    /// The ground surface the profile lays down (the parser's `ground_surface`, computed at import).
    pub ground_surface: Vec<SurfaceSegmentRecord>,
}

/// One `[texture]` of a spline profile: the bitmap file name and the alpha mode as written.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SplineTextureRecord {
    /// Texture bitmap file name.
    pub file: String,
    /// Alpha transparency mode, when the profile sets one.
    pub alpha_mode: Option<u32>,
}

/// One straight piece of a spline's ground surface: lateral offsets `x0 < x1` and heights (m)
/// relative to the datum. Computed at import by the parser's `ground_surface`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SurfaceSegmentRecord {
    /// Left end (m).
    pub x0: f32,
    /// Height at the left end (m).
    pub z0: f32,
    /// Right end (m).
    pub x1: f32,
    /// Height at the right end (m).
    pub z1: f32,
}

impl SurfaceSegmentRecord {
    /// Height at lateral offset `x` (extrapolated outside the segment).
    #[must_use]
    pub fn z_at(&self, x: f32) -> f32 {
        let dx = self.x1 - self.x0;
        if dx.abs() < 1e-9 {
            return self.z0.min(self.z1);
        }
        self.z0 + (self.z1 - self.z0) * (x - self.x0) / dx
    }
}

impl SplineRecord {
    /// Total width of the widest near-horizontal strip of the cross-sections (m). The same rule as
    /// the parser's `SplineProfile::flat_width` (strips with `|dz| < 0.15` m, the widest graphical
    /// profile wins); `opts-importer` tests the two against each other.
    #[must_use]
    pub fn flat_width(&self) -> f32 {
        const FLAT_DZ: f32 = 0.15;
        self.graphical_profiles
            .iter()
            .map(|g| {
                g.points
                    .windows(2)
                    .filter(|w| (w[1].z - w[0].z).abs() < FLAT_DZ)
                    .map(|w| (w[1].x - w[0].x).abs())
                    .sum::<f32>()
            })
            .fold(0.0, f32::max)
    }

    /// Height of the ground surface at lateral offset `x`; `None` where the profile lays down no
    /// surface. Same rule as the parser's `SplineProfile::surface_at`, over [`Self::ground_surface`].
    #[must_use]
    pub fn surface_at(&self, x: f32) -> Option<f32> {
        self.ground_surface
            .iter()
            .filter(|s| s.x0 - 1e-6 <= x && x <= s.x1 + 1e-6)
            .map(|s| s.z_at(x))
            .min_by(f32::total_cmp)
    }
}
