//! Round trips of the tile element lists (M-0177 S7c1): every list comes back equal to the parser.

use super::*;
use crate::map_spline::{spline_instance_from, spline_instance_to};
use crate::map_tile::map_tile_from_parsed;
use opts_omsi::formats::map::MapTile;

const TILE: &str = "[version]\n14\n\n[object]\n0\nSceneryobjects\\Generic\\car_park.sco\n42\n\
150.5\n120.25\n5.0\n90\n3\n-2\n1\nlabel\n\n[spline]\n0\nSplines\\road.sli\n77\n0\n0\n0\n0\n0\n0\n50\n0\n0\n0\n0\n0\n0\n0\n\n[rule]\n0\ntrafficdensity\n3.000\n1\n\n\
[rule]\n1\nspeedlimit\n30\n0\n\n[splineAttachement]\n0\nSceneryobjects\\Generic\\car_park.sco\n\
1001\n2\n4.25\n0.1\n12.5\n90\n0\n-3\n7\n140\n1\n1\n\n\nObject Nr. 5\n\n\
[splineAttachement_repeater]\n0\n17\n5\nSceneryobjects\\Generic\\car_park.sco\n1001\n0\n4.25\n\
0.1\n12.5\n90\n0\n-3\n7\n140\n1\n1\n1\nObject Nr. 6\n\n\
[attachObj]\n0\nSceneryobjects\\ASEAG\\Haltestelle_Linienmodul.sco\n15988\n15986\n0\n1\n90\n0\n\
0\n2\n396\nVaals Busstation\n\nObject Nr. 29\n";

#[test]
fn every_element_list_round_trips_to_the_parser_values() {
    let parsed = MapTile::from_text(TILE).unwrap();
    let back = TileElements::from_record(&map_tile_from_parsed(&parsed));
    assert_eq!(back.objects, map_tile_from_parsed(&parsed).objects);
    let spline_records: Vec<_> = parsed.splines.iter().map(spline_instance_from).collect();
    assert_eq!(back.splines, spline_records);
    assert_eq!(back.rules, parsed.rules);
    assert_eq!(back.spline_attachments, parsed.spline_attachments);
    assert_eq!(back.attached_objects, parsed.attached_objects);
}

#[test]
fn a_spline_record_copies_back_to_the_parser_value() {
    let parsed = MapTile::from_text(TILE).unwrap();
    let spline = &parsed.splines[0];
    assert_eq!(&spline_instance_to(&spline_instance_from(spline)), spline);
}

#[test]
fn the_fixture_has_every_kind() {
    let parsed = MapTile::from_text(TILE).unwrap();
    assert_eq!(parsed.objects.len(), 1);
    assert_eq!(parsed.splines.len(), 1);
    assert_eq!(parsed.rules.len(), 2);
    assert_eq!(parsed.spline_attachments.len(), 2);
    assert_eq!(parsed.attached_objects.len(), 1);
    assert!(parsed.spline_attachments[1].repeater.is_some());
}

#[test]
fn an_empty_record_gives_empty_lists() {
    let back = TileElements::from_record(&MapTileRecord::default());
    assert_eq!(back, TileElements::default());
}
