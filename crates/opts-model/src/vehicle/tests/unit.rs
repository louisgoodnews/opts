//! Unit tests of `opts-model/src/vehicle.rs`.

use super::*;

#[test]
fn a_definition_survives_a_toml_round_trip() {
    let v = VehicleDefinition {
        manufacturer: "MAN".into(),
        model: "SD202".into(),
        livery: "Default".into(),
        mass_tonnes: Some(11.5),
        axles: vec![
            AxleDefinition {
                longitudinal_m: 2.3,
                wheel_diameter_m: Some(1.0),
            },
            AxleDefinition {
                longitudinal_m: -3.1,
                wheel_diameter_m: None,
            },
        ],
        ..Default::default()
    };
    let back = VehicleDefinition::from_toml(&v.to_toml()).unwrap();
    assert_eq!(back, v);
}

#[test]
fn missing_fields_take_defaults_and_garbage_is_an_error() {
    let v = VehicleDefinition::from_toml("model = \"X\"").unwrap();
    assert_eq!(
        (v.schema, v.model.as_str(), v.axles.len()),
        (SCHEMA, "X", 0)
    );
    assert!(VehicleDefinition::from_toml("= =").is_err());
}
