//! Pinned output of the map draft: names, info and ailist references.
use super::*;

const GLOBAL: &[u8] = b"[name]\nGrundorf\n[friendlyname]\nGrundorf\n[description]\nA small map.\n[end]\n[standarddepot]\nGrundorf\n[map]\n0\n0\ntile_0_0.map\n";

fn map_fields(info: &Info) -> (&str, &str, i64, &str, &str, &str) {
    match info {
        Info::Map {
            friendly_name,
            description,
            tile_count,
            standard_depot,
            years,
            entry_points,
        } => (
            friendly_name,
            description,
            *tile_count,
            standard_depot,
            years,
            entry_points,
        ),
        _ => panic!("expected map info"),
    }
}

#[test]
fn a_manifest_gives_its_names_tiles_and_depot() {
    let (name, info, refs) = map_draft_parts(Some(GLOBAL), None, "Grundorf");
    assert_eq!(name, "Grundorf");
    assert_eq!(
        map_fields(&info),
        ("Grundorf", "A small map.", 1, "Grundorf", "", "")
    );
    assert!(refs.is_empty());
}

#[test]
fn ailist_vehicles_keep_order_and_duplicates_and_are_normalised() {
    let ailists = b"Bus1.bus\t1\nsign.cfg\nx\\Tram.OVH\nBus1.bus\n";
    let (_, _, refs) = map_draft_parts(Some(GLOBAL), Some(ailists), "Grundorf");
    let got: Vec<(&str, &str, &[String])> = refs
        .iter()
        .map(|(role, raw, cands)| (*role, raw.as_str(), cands.as_slice()))
        .collect();
    assert_eq!(
        got,
        vec![
            ("ai_vehicle", "Bus1.bus", &["Bus1.bus".to_string()][..]),
            ("ai_vehicle", "x\\Tram.OVH", &["x/Tram.OVH".to_string()][..]),
            ("ai_vehicle", "Bus1.bus", &["Bus1.bus".to_string()][..]),
        ]
    );
}

#[test]
fn an_unreadable_manifest_keeps_the_folder_name_and_its_ailist_refs() {
    let ailists = b"Bus1.bus\n";
    let (name, info, refs) = map_draft_parts(Some(b"[map"), Some(ailists), "Folder");
    assert_eq!(name, "Folder");
    assert_eq!(map_fields(&info), ("Folder", "", 0, "", "", ""));
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].1, "Bus1.bus");
}
