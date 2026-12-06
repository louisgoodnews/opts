//! Bus scan: decodes and parses one `.bus` manifest with `opts-omsi` and returns the
//! [`BusRecord`] (identity, description, mass, cabin, sound and driver camera).

use opts_model::{BusIdentity, BusRecord};
use opts_omsi::formats::text::decode_bytes;
use opts_omsi::formats::vehicles::BusManifest;

use crate::ScanError;

mod input;
pub mod model;
pub mod model_cfg;
mod raw;

pub use input::{vehicle_input_from_bytes, vehicle_input_from_manifest, vehicle_input_from_text};

/// Decodes the bytes of a `.bus` file and parses them into a [`BusRecord`].
///
/// # Errors
/// The file is not a readable vehicle manifest.
pub fn bus_from_bytes(bytes: &[u8]) -> Result<BusRecord, ScanError> {
    let text = decode_bytes(bytes);
    let manifest = BusManifest::parse(&text).map_err(|e| ScanError(e.to_string()))?;
    let mut record = bus_from_manifest(&manifest);
    raw::apply_first_blocks(&text, &mut record);
    Ok(record)
}

/// Converts a parsed manifest into its native record.
#[must_use]
pub fn bus_from_manifest(m: &BusManifest) -> BusRecord {
    BusRecord {
        identity: m.friendly_name.as_ref().map(|f| BusIdentity {
            manufacturer: f.manufacturer.clone(),
            model: f.model.clone(),
            livery: f.livery.clone(),
        }),
        description: m.description.clone(),
        mass_tonnes: m.mass_tonnes,
        cabin: m.passengercabin_cfg.clone(),
        sound: m.sound_cfg.clone(),
        has_driver_cam: !m.driver_cameras.is_empty(),
        vehicle_type: m.vehicle_type,
        script_share: m.script_share,
        couple_back: m.couple_back.clone(),
        couple_front: m.couple_front.clone(),
        model_cfg: m.model_cfg.clone(),
        paths_cfg: m.paths_cfg.clone(),
        passengercabin_cfg: m.passengercabin_cfg.clone(),
        sound_ai_cfg: m.sound_ai_cfg.clone(),
        scripts: m.scripts.clone(),
        constfiles: m.constfiles.clone(),
        varnamelists: m.varnamelists.clone(),
        stringvarnamelists: m.stringvarnamelists.clone(),
        ..BusRecord::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUS: &str = "[friendlyname]\nMAN\nSD202\nBVG\n\n[description]\nCity bus\n[end]\n\n[mass]\n11.5\n\n[sound]\nsound.cfg\n\n[passengercabin]\npax.cfg\n\n[add_camera_driver]\n0.3\n1.0\n1.2\n60\n0\n0\n0\n";

    #[test]
    fn a_rail_unit_yields_type_script_share_and_couplings() {
        let r = bus_from_bytes(
            b"[type]\n2\n[scriptshare]\n[couple_back]\nTrailer.bus\n0\n[couple_front]\nFront.ovh\ntrue\n",
        )
        .unwrap();
        assert_eq!(r.vehicle_type, Some(2));
        assert!(r.script_share);
        assert_eq!(r.couple_back.as_deref(), Some("Trailer.bus"));
        assert_eq!(r.couple_front.as_deref(), Some("Front.ovh"));
    }

    #[test]
    fn a_plain_bus_has_no_type_coupling_or_script_share() {
        let r = bus_from_bytes(BUS.as_bytes()).unwrap();
        assert_eq!(r.vehicle_type, None);
        assert!(!r.script_share);
        assert_eq!(r.couple_back, None);
        assert_eq!(r.couple_front, None);
    }

    #[test]
    fn a_bus_manifest_yields_identity_mass_files_and_driver_camera() {
        let r = bus_from_bytes(BUS.as_bytes()).unwrap();
        assert_eq!(
            r.identity,
            Some(BusIdentity {
                manufacturer: "MAN".into(),
                model: "SD202".into(),
                livery: "BVG".into(),
            })
        );
        assert_eq!(r.description, vec!["City bus"]);
        assert_eq!(r.mass_tonnes, Some(11.5));
        assert_eq!(r.cabin.as_deref(), Some("pax.cfg"));
        assert_eq!(r.sound.as_deref(), Some("sound.cfg"));
        assert!(r.has_driver_cam);
    }

    #[test]
    fn a_manifest_without_a_name_has_no_identity() {
        let r = bus_from_bytes(b"[mass]\n9.0\n").unwrap();
        assert_eq!(r.identity, None);
        assert!(!r.has_driver_cam);
    }

    const REFS: &str = "[model]\nmodel.cfg\n\n[paths]\npaths.cfg\n\n[passengercabin]\npax.cfg\n\n[sound_ai]\nsound_ai.cfg\n\n[script]\n2\na.osc\nb.osc\n\n[constfile]\n1\nconst.txt\n\n[varnamelist]\n1\nvars.txt\n\n[stringvarnamelist]\n1\nstrings.txt\n";

    #[test]
    fn a_bus_manifest_yields_the_file_references_of_the_parser() {
        let r = bus_from_bytes(REFS.as_bytes()).unwrap();
        let m = BusManifest::parse(REFS).unwrap();
        assert_eq!(r.model_cfg.as_deref(), Some("model.cfg"));
        assert_eq!(r.model_cfg, m.model_cfg);
        assert_eq!(r.paths_cfg.as_deref(), Some("paths.cfg"));
        assert_eq!(r.paths_cfg, m.paths_cfg);
        assert_eq!(r.passengercabin_cfg.as_deref(), Some("pax.cfg"));
        assert_eq!(r.passengercabin_cfg, m.passengercabin_cfg);
        assert_eq!(r.sound_ai_cfg.as_deref(), Some("sound_ai.cfg"));
        assert_eq!(r.sound_ai_cfg, m.sound_ai_cfg);
    }

    #[test]
    fn a_bus_manifest_yields_the_file_lists_of_the_parser_in_order() {
        let r = bus_from_bytes(REFS.as_bytes()).unwrap();
        let m = BusManifest::parse(REFS).unwrap();
        assert_eq!(r.scripts, vec!["a.osc", "b.osc"]);
        assert_eq!(r.scripts, m.scripts);
        assert_eq!(r.constfiles, vec!["const.txt"]);
        assert_eq!(r.constfiles, m.constfiles);
        assert_eq!(r.varnamelists, vec!["vars.txt"]);
        assert_eq!(r.varnamelists, m.varnamelists);
        assert_eq!(r.stringvarnamelists, vec!["strings.txt"]);
        assert_eq!(r.stringvarnamelists, m.stringvarnamelists);
    }

    #[test]
    fn a_manifest_without_references_has_none() {
        let r = bus_from_bytes(b"[mass]\n9.0\n").unwrap();
        assert_eq!(r.model_cfg, None);
        assert_eq!(r.paths_cfg, None);
        assert_eq!(r.passengercabin_cfg, None);
        assert_eq!(r.sound_ai_cfg, None);
        assert!(r.scripts.is_empty());
        assert!(r.constfiles.is_empty());
        assert!(r.varnamelists.is_empty());
        assert!(r.stringvarnamelists.is_empty());
    }
}
