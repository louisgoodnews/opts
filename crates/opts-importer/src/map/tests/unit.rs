//! Unit tests of `opts-importer/src/map.rs`.

use super::*;

const GLOBAL: &str = "[name]\nGrundorf\n[friendlyname]\nGrundorf\n[description]\nA small map.\n[end]\n[standarddepot]\nGrundorf\n[map]\n0\n0\ntile_0_0.map\n[map]\n0\n-1\ntile_0_-1.map\n";

#[test]
fn a_manifest_yields_names_tiles_and_depot() {
    let r = map_from_bytes(GLOBAL.as_bytes(), None).unwrap();
    assert_eq!(r.name, "Grundorf");
    assert_eq!(r.friendly_name.as_deref(), Some("Grundorf"));
    assert_eq!(r.description, vec!["A small map."]);
    assert_eq!(r.tile_count, 2);
    assert_eq!(r.standard_depot.as_deref(), Some("Grundorf"));
    assert!(r.entry_points.is_empty());
    assert!(r.ailist_vehicles.is_empty());
}

#[test]
fn ailists_yield_bus_and_ovh_files_in_order_with_duplicates() {
    let ailists = b"Bus1.bus\t1\t2\nsign.cfg\nTram.OVH\t3\n  Bus1.bus \t4\nBus1.bus\n";
    let r = map_from_bytes(GLOBAL.as_bytes(), Some(ailists)).unwrap();
    assert_eq!(
        r.ailist_vehicles,
        vec!["Bus1.bus", "Tram.OVH", "Bus1.bus", "Bus1.bus"]
    );
}

#[test]
fn a_vehicle_name_after_a_tab_is_not_a_reference() {
    // Only the first column counts: a `.bus` after a tab is not a vehicle line.
    assert!(ailist_vehicles(b"sign.cfg\tBus1.bus\n\n").is_empty());
}
