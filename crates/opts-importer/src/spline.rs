//! Spline scan: parses one `.sli` cross-section profile with `opts-omsi` and returns the
//! [`SplineRecord`] (the textures, the scalar settings, the height strips, the ribbon profiles,
//! the paths and the rail geometry, all copied from the parser).

mod profile;

use opts_model::{spline::SurfaceSegmentRecord, SplineRecord, SplineTextureRecord};
use opts_omsi::formats::scenery::SplineProfile;

use crate::ScanError;

/// Parses the bytes of a `.sli` file into a [`SplineRecord`].
///
/// # Errors
/// The bytes are not a readable spline profile.
pub fn spline_from_bytes(bytes: &[u8]) -> Result<SplineRecord, ScanError> {
    let sli = SplineProfile::parse(bytes).map_err(|e| ScanError(e.to_string()))?;
    Ok(spline_from_profile(&sli))
}

/// Converts a parsed spline profile into its native record.
#[must_use]
pub fn spline_from_profile(sli: &SplineProfile) -> SplineRecord {
    SplineRecord {
        textures: sli
            .textures
            .iter()
            .map(|t| SplineTextureRecord {
                file: t.file.clone(),
                alpha_mode: t.alpha_mode,
            })
            .collect(),
        length: sli.length,
        half_cant_width: sli.half_cant_width,
        scale_tex_by_length: sli.scale_tex_by_length,
        render_type: sli.render_type.clone(),
        only_editor: sli.only_editor,
        height_profiles: sli.height_profiles.iter().map(profile::height).collect(),
        graphical_profiles: sli
            .graphical_profiles
            .iter()
            .map(profile::graphical)
            .collect(),
        paths: sli.paths.iter().map(profile::path).collect(),
        rail_enh: sli.rail_enh.as_ref().map(profile::rail),
        ground_surface: sli
            .ground_surface()
            .iter()
            .map(|g| SurfaceSegmentRecord {
                x0: g.x0,
                z0: g.z0,
                x1: g.x1,
                z1: g.z1,
            })
            .collect(),
    }
}

#[cfg(test)]
#[path = "spline/tests/unit.rs"]
mod tests;
