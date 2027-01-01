//! Unit tests of `opts-importer/src/map_tile_overlay.rs`.

use super::*;
use crate::map_tile::map_tile_from_bytes;

const BASE: &str = "[version]\n14\n\n[object]\n0\nSceneryobjects\\a.sco\n100\n10\n20\n0\n\
90\n0\n0\n0\nObject Nr. 1\n\n[object]\n0\nSceneryobjects\\b.sco\n101\n30\n40\n0\n90\n0\n0\n0\n\
Object Nr. 2\n\n[rule]\n0\ntrafficdensity\n1.0\n0\n\n";

fn read(folder: &str, text: &str) -> OverlayFile {
    OverlayFile::Read {
        folder: folder.into(),
        bytes: text.as_bytes().to_vec(),
    }
}

#[test]
fn an_overlay_tile_equals_the_parser_after_apply_overlay() {
    let overlay = "[selobject]\n100\n[delete]\n";
    let mut parsed = MapTile::from_text(BASE).unwrap();
    parsed.apply_overlay(&TileOverlay::from_text(overlay));
    let expected = map_tile_from_parsed(&parsed);
    let got = map_tile_with_overlays(Some(BASE.as_bytes()), &[read("map", overlay)]).unwrap();
    assert_eq!(got, expected);
    assert_eq!(got.objects.len(), 1);
    assert_eq!(got.objects[0].id_code, 101);
}

#[test]
fn a_tile_without_overlays_equals_one_parse() {
    let got = map_tile_with_overlays(Some(BASE.as_bytes()), &[]).unwrap();
    assert_eq!(got, map_tile_from_bytes(BASE.as_bytes()).unwrap());
}

#[test]
fn an_unreadable_overlay_warns_in_its_place() {
    let overlays = [
        OverlayFile::Unreadable("Chrono overlay x unreadable: gone".into()),
        read("day2", "[selobject]\n101\n[delete]\n"),
    ];
    let got = map_tile_with_overlays(Some(BASE.as_bytes()), &overlays).unwrap();
    assert_eq!(
        got.warnings.first().unwrap(),
        "Chrono overlay x unreadable: gone"
    );
    assert_eq!(got.objects.len(), 1);
    assert_eq!(got.objects[0].id_code, 100);
}

#[test]
fn a_chrono_only_tile_starts_empty_and_takes_the_overlay_version() {
    let got = map_tile_with_overlays(None, &[read("new", "[version]\n12\n\n")]).unwrap();
    assert_eq!(got.version, Some(12));
    assert!(got.objects.is_empty());
}

#[test]
fn apply_overlays_to_parsed_matches_full_parse() {
    let overlay = "[selobject]\n100\n[delete]\n";
    let mut parsed = MapTile::from_text(BASE).unwrap();
    let reused = apply_overlays_to_parsed(&mut parsed, &[read("map", overlay)]);
    let reparsed = map_tile_with_overlays(Some(BASE.as_bytes()), &[read("map", overlay)]).unwrap();
    assert_eq!(reused, reparsed);
}
