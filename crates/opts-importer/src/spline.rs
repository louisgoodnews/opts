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
mod tests {
    use super::*;

    /// Every keyword of the spline format once, with a second texture and a second path.
    const SLI: &str = "[length]\n10\n[halfcantwidth]\n2.5\n[scaletexbylength]\n[rendertype]\n4\n\
        [onlyeditor]\n[heightprofile]\n-5.75\n-3.75\n0.25\n0.5\n[texture]\nroad.bmp\n[texture]\nbank.bmp\n\
        [profile]\n0\n[profilepnt]\n-2\n0.1\n0.5\n0.2\n[profilepnt]\n2\n0.1\n0.5\n0.2\n\
        [path]\n0\n-2.5\n0.125\n3\n1\n[path_2]\n1\n2.5\n0\n1.5\n0\n7\n\
        [rail_enh]\n25\n1\n0.5\n0.1\n2\n0.3\n0.05\n1.5\n";

    #[test]
    fn a_profile_yields_its_texture_files_in_order() {
        let r = spline_from_bytes(
            b"[length]\n10\n[texture]\nroad.bmp\n[texture]\nbank.bmp\n[profile]\n0\n",
        )
        .unwrap();
        let files: Vec<&str> = r.textures.iter().map(|t| t.file.as_str()).collect();
        assert_eq!(files, vec!["road.bmp", "bank.bmp"]);
    }

    #[test]
    fn the_scalar_settings_equal_the_parser_values() {
        let sli = SplineProfile::parse(SLI.as_bytes()).unwrap();
        let r = spline_from_profile(&sli);
        assert_eq!(r.length, sli.length);
        assert_eq!(r.half_cant_width, sli.half_cant_width);
        assert_eq!(r.scale_tex_by_length, sli.scale_tex_by_length);
        assert_eq!(r.render_type, sli.render_type);
        assert_eq!(r.only_editor, sli.only_editor);
        assert_eq!(r.length, Some(10.0));
        assert_eq!(r.render_type.as_deref(), Some("4"));
        assert!(r.only_editor && r.scale_tex_by_length);
    }

    #[test]
    fn the_flat_width_equals_the_parser() {
        let sli = SplineProfile::parse(SLI.as_bytes()).unwrap();
        let r = spline_from_profile(&sli);
        assert_eq!(r.flat_width(), sli.flat_width());
        assert!(r.flat_width() > 0.0);
    }

    #[test]
    fn the_ground_surface_equals_the_parser_segments_field_by_field() {
        // `[onlyeditor]` profiles have no surface, so the test drops that keyword.
        let sli = SplineProfile::parse(SLI.replace("[onlyeditor]\n", "").as_bytes()).unwrap();
        let r = spline_from_profile(&sli);
        let want = sli.ground_surface();
        assert!(!want.is_empty(), "the test profile has a flat ribbon");
        assert_eq!(r.ground_surface.len(), want.len());
        for (a, b) in r.ground_surface.iter().zip(&want) {
            assert_eq!((a.x0, a.z0, a.x1, a.z1), (b.x0, b.z0, b.x1, b.z1));
            assert_eq!(a.z_at(0.5), b.z_at(0.5));
        }
        for x in [-6.0_f32, -3.0, 0.0, 0.5, 2.0, 6.0] {
            assert_eq!(r.surface_at(x), sli.surface_at(x), "x = {x}");
        }
    }

    #[test]
    fn the_lists_equal_the_parser_values_field_by_field() {
        let sli = SplineProfile::parse(SLI.as_bytes()).unwrap();
        let r = spline_from_profile(&sli);
        assert_eq!(r.height_profiles.len(), 1);
        let (h, w) = (&r.height_profiles[0], &sli.height_profiles[0]);
        assert_eq!(
            (h.x_start, h.x_end, h.z_start, h.z_end),
            (w.x_start, w.x_end, w.z_start, w.z_end)
        );
        assert_eq!(r.graphical_profiles.len(), sli.graphical_profiles.len());
        let (g, v) = (&r.graphical_profiles[0], &sli.graphical_profiles[0]);
        assert_eq!(g.texture_index, v.texture_index);
        assert_eq!(g.points.len(), v.points.len());
        for (a, b) in g.points.iter().zip(&v.points) {
            assert_eq!((a.x, a.z, a.u, a.v_slope), (b.x, b.z, b.u, b.v_slope));
        }
        assert_eq!(r.paths.len(), 2);
        for (a, b) in r.paths.iter().zip(&sli.paths) {
            assert_eq!(a.path_type, b.path_type);
            assert_eq!(
                (a.offset_x, a.offset_z, a.width),
                (b.offset_x, b.offset_z, b.width)
            );
            assert_eq!(a.direction, b.direction);
            assert_eq!(a.extra, b.extra);
        }
        assert_eq!(r.paths[1].extra, Some(7));
        let (rail, want) = (r.rail_enh.as_ref().unwrap(), sli.rail_enh.as_ref().unwrap());
        assert_eq!(rail.rail_length, want.rail_length);
        assert_eq!(rail.joints, want.joints);
        assert_eq!(rail.wavelength_z, want.wavelength_z);
        assert_eq!(rail.amplitude_z, want.amplitude_z);
        assert_eq!(rail.power_z, want.power_z);
    }
}
