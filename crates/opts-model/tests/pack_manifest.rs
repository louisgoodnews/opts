//! Integration tests for TOML native pack manifests (`D-P23-1`, `D-P23-2`, `D-P23-3`).

use opts_model::pack::{PackError, PackManifest, VehicleKind, VehicleManifest};
use opts_model::pack_validate::PartManifest;

#[test]
fn mini_pack_fixture_validates_end_to_end() {
    let pack = PackManifest::from_toml(include_str!("fixtures/mini_pack/pack.toml"))
        .expect("pack.toml should parse and validate");
    assert_eq!(pack.id, "mini_pack");
    assert_eq!(pack.axes.up, "+Y");

    let vehicle = VehicleManifest::from_toml(include_str!(
        "fixtures/mini_pack/vehicles/buses/mini_bus/vehicle.toml"
    ))
    .expect("vehicle.toml should parse and validate");
    assert_eq!(vehicle.kind, VehicleKind::Bus);

    let body = PartManifest::from_toml(include_str!(
        "fixtures/mini_pack/vehicles/buses/mini_bus/parts/body.toml"
    ))
    .expect("body.toml should parse and validate");
    vehicle
        .validate_parts(&[body])
        .expect("parts should satisfy expected_uuids");
}

#[test]
fn rejects_non_vbl_behaviour_and_path_traversal() {
    let bad_script = r#"
uuid = "11111111-1111-1111-1111-111111111111"
id = "bad"
kind = "bus"
badge = "Bad"
plate = "XX 0"
default_repaint = "default"
root_part = "parts/body.toml"

[behaviour]
source = "scripts/bad.osc"
"#;
    assert!(matches!(
        VehicleManifest::from_toml(bad_script),
        Err(PackError::InvalidPath(_))
    ));

    let bad_part = r#"
uuid = "11111111-1111-1111-1111-111111111111"
mesh = "../escape.glb"
origin = [0.0, 0.0, 0.0]
"#;
    assert!(matches!(
        PartManifest::from_toml(bad_part),
        Err(PackError::InvalidPath(_))
    ));
}

#[test]
fn rejects_duplicate_and_missing_uuids() {
    let vehicle = VehicleManifest::from_toml(include_str!(
        "fixtures/mini_pack/vehicles/buses/mini_bus/vehicle.toml"
    ))
    .unwrap();
    let body = PartManifest::from_toml(include_str!(
        "fixtures/mini_pack/vehicles/buses/mini_bus/parts/body.toml"
    ))
    .unwrap();
    assert!(matches!(
        vehicle.validate_parts(&[body.clone(), body]),
        Err(PackError::DuplicateUuid(_))
    ));
    assert!(matches!(
        vehicle.validate_parts(&[]),
        Err(PackError::MissingUuid(_))
    ));
}
