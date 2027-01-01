//! Unit tests of `opts-importer/src/map_tile_rules.rs`.

use super::*;
use opts_omsi::formats::map::MapTile;

const TILE: &str = "[version]\n14\n\n[object]\n0\nSceneryobjects\\Generic\\light.sco\n5\n\
1\n2\n3\n90\n0\n0\n0\n\n[rule]\n0\ntrafficdensity\n3.000\n1\n\n\
[rule]\n1\nspeedlimit\n30\n0\nObject Nr. 0\n";

#[test]
fn every_rule_field_matches_the_parser() {
    let parsed = MapTile::from_text(TILE).unwrap();
    assert_eq!(parsed.rules.len(), 2);
    for (rec, r) in parsed.rules.iter().map(rule_from).zip(&parsed.rules) {
        assert_eq!(rec.owner, r.owner.map(|o| owner_from(&o)));
        assert_eq!(rec.path_index, r.path_index);
        assert_eq!(rec.rule_type, r.rule_type);
        assert_eq!(rec.value, r.value);
        assert_eq!(rec.flag, r.flag);
    }
}

#[test]
fn a_rule_gets_the_object_it_follows_as_owner() {
    let parsed = MapTile::from_text(TILE).unwrap();
    let first = rule_from(&parsed.rules[0]);
    assert_eq!(first.rule_type, "trafficdensity");
    assert_eq!(first.value, 3.0);
    assert!(matches!(first.owner, Some(RuleOwnerRecord::Object { .. })));
}

#[test]
fn both_owner_kinds_copy_index_and_id() {
    let s = owner_from(&RuleOwner::Spline {
        index: 4,
        id_code: 9,
    });
    let o = owner_from(&RuleOwner::Object {
        index: 2,
        id_code: 8,
    });
    assert_eq!(
        s,
        RuleOwnerRecord::Spline {
            index: 4,
            id_code: 9
        }
    );
    assert_eq!(
        o,
        RuleOwnerRecord::Object {
            index: 2,
            id_code: 8
        }
    );
}
