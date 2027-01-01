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
#[path = "map_tile_rules/tests/unit.rs"]
mod tests;
