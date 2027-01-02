//! The model-level record of a `.bus` manifest: friendly identity, the `model.cfg` reference and
//! the camera values (M-0177 S2). Every value is the parser's own, copied field by field.

use opts_model::{BusCamera, BusCameraSet, BusIdentity, BusMirrorCamera, BusModelRecord};
use opts_omsi::formats::text::decode_bytes;
use opts_omsi::formats::vehicles::{
    BusCamera as OmsiCamera, BusManifest, BusMirrorCamera as OmsiMirror,
};

use crate::ScanError;

/// The model record of a parsed manifest.
#[must_use]
pub fn bus_model_from_manifest(m: &BusManifest) -> BusModelRecord {
    BusModelRecord {
        friendly_name: m.friendly_name.as_ref().map(|f| BusIdentity {
            manufacturer: f.manufacturer.clone(),
            model: f.model.clone(),
            livery: f.livery.clone(),
        }),
        model_cfg: m.model_cfg.clone(),
        mass_tonnes: m.mass_tonnes,
        cameras: camera_set(m),
    }
}

/// Parses the bytes of a `.bus` file and returns its model record.
///
/// # Errors
/// The bytes are not a readable vehicle manifest.
pub fn bus_model_from_bytes(bytes: &[u8]) -> Result<BusModelRecord, ScanError> {
    let m = BusManifest::parse(&decode_bytes(bytes)).map_err(|e| ScanError(e.to_string()))?;
    Ok(bus_model_from_manifest(&m))
}

/// The camera values of a parsed manifest, in file order.
fn camera_set(m: &BusManifest) -> BusCameraSet {
    BusCameraSet {
        driver: m.driver_cameras.iter().map(camera).collect(),
        pax: m.pax_cameras.iter().map(camera).collect(),
        mirror: m.mirror_cameras.iter().map(mirror).collect(),
        std_camera_index: m.std_camera_index,
        outside_camera_center: m.outside_camera_center.map(|v| v.to_array()),
    }
}

/// One view camera preset as the record holds it.
fn camera(c: &OmsiCamera) -> BusCamera {
    BusCamera {
        x: c.x,
        y: c.y,
        z: c.z,
        dist: c.dist,
        fov_deg: c.fov_deg,
        yaw_deg: c.yaw_deg,
        pitch_deg: c.pitch_deg,
        is_driver: c.is_driver,
        is_schedule_view: c.is_schedule_view,
        is_ticket_view: c.is_ticket_view,
    }
}

/// One mirror camera as the record holds it.
fn mirror(c: &OmsiMirror) -> BusMirrorCamera {
    BusMirrorCamera {
        x: c.x,
        y: c.y,
        z: c.z,
        param4: c.param4,
        fov_deg: c.fov_deg,
        yaw_deg: c.yaw_deg,
        pitch_deg: c.pitch_deg,
        param8: c.param8,
    }
}

#[cfg(test)]
#[path = "model/tests/unit.rs"]
mod tests;
