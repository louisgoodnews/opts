//! Spline scan: parses one `.sli` cross-section profile with `opts-omsi` and returns the
//! [`SplineRecord`] (the texture files the profile names, in file order).

use opts_model::SplineRecord;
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
        textures: sli.textures.iter().map(|t| t.file.clone()).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_yields_its_texture_files_in_order() {
        let r = spline_from_bytes(
            b"[length]\n10\n[texture]\nroad.bmp\n[texture]\nbank.bmp\n[profile]\n0\n",
        )
        .unwrap();
        assert_eq!(r.textures, vec!["road.bmp", "bank.bmp"]);
    }
}
