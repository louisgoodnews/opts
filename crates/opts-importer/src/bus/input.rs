//! Plain vehicle inputs of the simulation, filled from a parsed `.bus` manifest (M-0178 S2).
//!
//! The values are the parser's own: the singular fields are the parser's kept values and the
//! axles and file lists are its collected entries, so a repeated block behaves as the parser
//! defines it (last well-formed value wins; axles and lists append).

use opts_model::{AxleInput, VehicleInput};
use opts_omsi::formats::text::decode_bytes;
use opts_omsi::formats::vehicles::{BusAxle, BusManifest};

use crate::ScanError;

/// The simulation inputs of a parsed manifest.
#[must_use]
pub fn vehicle_input_from_manifest(m: &BusManifest) -> VehicleInput {
    VehicleInput {
        mass_tonnes: m.mass_tonnes,
        bounding_box: m
            .bounding_box
            .map(|(extents, centre)| (extents.to_array(), centre.to_array())),
        axles: m.axles.iter().map(axle_input).collect(),
        centre_of_gravity_height: m.extras.centre_of_gravity_height,
        inertia_t_m2: m.extras.inertia_t_m2,
        roll_resistance_n: m.extras.roll_resistance_n,
        scripts: m.scripts.clone(),
        varnamelists: m.varnamelists.clone(),
        stringvarnamelists: m.stringvarnamelists.clone(),
        constfiles: m.constfiles.clone(),
    }
}

/// Parses the text of a `.bus` manifest and returns its simulation inputs.
///
/// # Errors
/// The text is not a readable vehicle manifest.
pub fn vehicle_input_from_text(text: &str) -> Result<VehicleInput, ScanError> {
    let m = BusManifest::parse(text).map_err(|e| ScanError(e.to_string()))?;
    Ok(vehicle_input_from_manifest(&m))
}

/// Decodes the bytes of a `.bus` file and returns its simulation inputs.
///
/// # Errors
/// The bytes are not a readable vehicle manifest.
pub fn vehicle_input_from_bytes(bytes: &[u8]) -> Result<VehicleInput, ScanError> {
    vehicle_input_from_text(&decode_bytes(bytes))
}

/// One axle of the manifest as the simulation reads it.
fn axle_input(a: &BusAxle) -> AxleInput {
    AxleInput {
        longitudinal_m: a.longitudinal_m,
        max_width_m: a.max_width_m,
        min_width_m: a.min_width_m,
        wheel_diameter_m: a.wheel_diameter_m,
        spring_rate: a.spring_rate,
        max_force: a.max_force,
        damping: a.damping,
        is_driven: a.is_driven,
    }
}

#[cfg(test)]
#[path = "input/tests/unit.rs"]
mod tests;
