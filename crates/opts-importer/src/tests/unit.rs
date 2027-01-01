//! Unit tests of `opts-importer/src/lib.rs`.

use super::*;

const BUS: &str = "[friendlyname]\nMAN\nSD202\nBVG\n\n[mass]\n11.5\n\n[axle]\n2.3\n1.0\n0\n0\n0\n0\n0\n[axle]\n-3.1\n1.0\n0\n0\n0\n0\n0\n";

#[test]
fn a_bus_file_becomes_a_native_vehicle_that_round_trips_through_toml() {
    let v = import_vehicle(BUS.as_bytes()).unwrap();
    assert_eq!(
        (v.manufacturer.as_str(), v.model.as_str()),
        ("MAN", "SD202")
    );
    let back = VehicleDefinition::from_toml(&v.to_toml()).unwrap();
    assert_eq!(back, v);
}

#[test]
fn a_vehicle_without_a_name_imports_with_empty_names() {
    let v = import_vehicle(b"[mass]\n9.0\n").unwrap();
    assert!(v.model.is_empty());
}
