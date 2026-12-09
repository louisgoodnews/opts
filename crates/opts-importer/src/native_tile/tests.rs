//! The one-tile importer on a synthetic tile (no OMSI asset is copied into the repository).

use super::*;
use opts_omsi::formats::map::MapTile;

/// A synthetic tile with two objects, in the layout the tile parser reads.
const TILE: &str = "[version]\n14\n\n\
[object]\n0\nSceneryobjects\\Generic\\car_park.sco\n42\n150.5\n120.25\n5.0\n90\n3\n-2\n1\nlabel\n\n\
[object]\n0\nSceneryobjects\\Generic\\bench.sco\n43\n10.0\n-4.5\n0.0\n180\n0\n0\n0\n\n";

#[test]
fn the_importer_keeps_every_object_in_order() {
    let tile = native_tile_from_bytes(TILE.as_bytes()).unwrap();
    let ids: Vec<u64> = tile.objects.iter().map(|o| o.id_code).collect();
    assert_eq!(ids, vec![42, 43]);
}

#[test]
fn an_object_copies_its_values_and_only_the_path_separators_change() {
    let parsed = MapTile::from_text(TILE).unwrap();
    let record = crate::map_tile::map_tile_from_parsed(&parsed);
    let tile = native_tile_from_record(&record);
    let first = &tile.objects[0];
    assert_eq!(first.sco_file, "Sceneryobjects/Generic/car_park.sco");
    assert_eq!(first.position, [150.5, 120.25, 5.0]);
    assert_eq!(first.heading_deg, 90.0);
    assert_eq!(first.pitch_deg, Some(3.0));
    assert_eq!(first.roll_deg, Some(-2.0));
    assert_eq!(first.string_vars, vec!["label".to_string()]);
}

#[test]
fn the_imported_tile_survives_the_toml_form() {
    let tile = native_tile_from_bytes(TILE.as_bytes()).unwrap();
    let text = tile.to_toml().unwrap();
    assert_eq!(NativeTile::from_toml(&text).unwrap(), tile);
}
