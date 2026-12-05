//! Shared fixture of the kinematics suite: the synthetic transit bus, as its plain inputs.

use opts_model::{AxleInput, VehicleInput};

/// Helper constructing a synthetic standard transit bus (its plain [`VehicleInput`]).
pub(super) fn make_test_manifest(
    mass_tonnes: Option<f32>,
    wheel_diameter: Option<f32>,
) -> VehicleInput {
    VehicleInput {
        mass_tonnes,
        axles: vec![
            AxleInput {
                longitudinal_m: 3.25,
                max_width_m: Some(2.45),
                min_width_m: None,
                wheel_diameter_m: wheel_diameter,
                spring_rate: Some(280.0),
                max_force: Some(120.0),
                damping: Some(18.0),
                is_driven: false,
            },
            AxleInput {
                longitudinal_m: -2.60,
                max_width_m: Some(2.45),
                min_width_m: None,
                wheel_diameter_m: wheel_diameter,
                spring_rate: Some(340.0),
                max_force: Some(150.0),
                damping: Some(22.0),
                is_driven: true,
            },
        ],
        ..VehicleInput::default()
    }
}
