//! The traffic rules of a map tile (M-0177 S6b2): copies the parser's `[rule]` fields into the
//! `opts-model` records, field by field. No value is changed.

use opts_model::{MapTrafficRuleRecord, RuleOwnerRecord};
use opts_omsi::formats::map::{MapTrafficRule, RuleOwner};

/// Copies one parsed traffic rule into the record.
#[must_use]
pub fn rule_from(r: &MapTrafficRule) -> MapTrafficRuleRecord {
    MapTrafficRuleRecord {
        owner: r.owner.map(|o| owner_from(&o)),
        path_index: r.path_index,
        rule_type: r.rule_type.clone(),
        value: r.value,
        flag: r.flag,
    }
}

/// Copies the owner of a rule, spline or object, with its index and ID code.
#[must_use]
pub fn owner_from(o: &RuleOwner) -> RuleOwnerRecord {
    match *o {
        RuleOwner::Spline { index, id_code } => RuleOwnerRecord::Spline { index, id_code },
        RuleOwner::Object { index, id_code } => RuleOwnerRecord::Object { index, id_code },
    }
}

#[cfg(test)]
mod tests {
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
}
