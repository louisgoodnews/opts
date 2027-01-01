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
#[path = "bus/tests/unit.rs"]
mod tests;
