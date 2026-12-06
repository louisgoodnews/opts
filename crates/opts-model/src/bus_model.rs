//! The model-level record of a vehicle manifest (`.bus`): its friendly identity, the reference
//! to its 3D model configuration (`model.cfg`) and its camera values.

use crate::bus::BusIdentity;
use crate::bus_camera::BusCameraSet;

/// What a vehicle manifest says about its model, as plain values.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BusModelRecord {
    /// Friendly identity (`[friendlyname]`: manufacturer, model, livery), when set.
    pub friendly_name: Option<BusIdentity>,
    /// 3D model configuration file (`model.cfg`), as written, when set.
    pub model_cfg: Option<String>,
    /// Curb mass of the vehicle in tonnes, as the manifest states it, when set.
    pub mass_tonnes: Option<f32>,
    /// The camera values of the manifest.
    pub cameras: BusCameraSet,
}
