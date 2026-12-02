//! The texchange masters of a vehicle model (ISS-130): the `[texchanges]` files of its model
//! config, read at each vehicle load. Paths are relative to the vehicle folder.

use std::collections::HashMap;
use std::path::Path;

use opts_core::formats::vehicles::model::ModelConfig;
use opts_core::formats::vehicles::texchange_defaults;

use crate::WorldLoadJob;

/// Master name (lower case) → the file of its default entry, from every `[texchanges]` file of
/// `model`. A file that cannot be read is reported as a load failure.
pub(crate) fn texchange_map(
    job: &mut WorldLoadJob,
    vehicle_dir: &Path,
    model: &ModelConfig,
) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for rel in &model.texchanges {
        let Some(path) = job.install.find_in(vehicle_dir, rel) else {
            job.cache
                .stats
                .failures
                .push(format!("texchange file not found: {rel}"));
            continue;
        };
        match std::fs::read(&path) {
            Ok(bytes) => out.extend(texchange_defaults(&String::from_utf8_lossy(&bytes))),
            Err(e) => job.cache.stats.failures.push(format!(
                "texchange file read failed {}: {e}",
                path.display()
            )),
        }
    }
    out
}
