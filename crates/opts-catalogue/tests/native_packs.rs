//! Integration tests for native content pack discovery (`M-0207`).

use std::path::Path;

use opts_catalogue::native_packs::scan_native_packs;
use opts_model::pack::VehicleKind;

#[test]
fn scans_missing_root_as_empty() {
    let missing = Path::new(env!("CARGO_MANIFEST_DIR")).join("does_not_exist_packs_root");
    let packs = scan_native_packs(&missing).expect("missing root should return empty");
    assert!(packs.is_empty());
}

#[test]
fn scans_mini_pack_fixture_and_resolves_vbl() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../opts-model/tests/fixtures");
    let packs = scan_native_packs(&fixtures).expect("fixture pack should scan cleanly");
    assert_eq!(packs.len(), 1);
    let pack = &packs[0];
    assert_eq!(pack.pack.id, "mini_pack");
    assert_eq!(pack.vehicles.len(), 1);
    let vehicle = &pack.vehicles[0];
    assert_eq!(vehicle.manifest.id, "mini_bus");
    assert_eq!(vehicle.manifest.kind, VehicleKind::Bus);
    assert!(vehicle.behaviour_path.is_file());
    assert_eq!(vehicle.parts.len(), 1);
    let rec = vehicle.to_vehicle_record(&pack.pack.maker, 42);
    assert_eq!(rec.entity_id, 42);
    assert_eq!(rec.id, "mini_bus");
    assert_eq!(rec.class.as_deref(), Some("road"));
    assert_eq!(rec.manufacturer, "OPTS Clean-Room Test");
    assert_eq!(rec.model, "Mini Bus");

    let compiled = vehicle
        .compile_behaviour()
        .expect("fixture .vbl should compile cleanly");
    assert_eq!(compiled.doc.name, "MiniBus");
    assert!(compiled.opts_script.contains("18500.00"));
}
