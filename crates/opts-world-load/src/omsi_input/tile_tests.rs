//! Tests of the tile inputs: the rule kind table against the parser, and the field copies.

use super::tile::{kind_of, MapRuleKind};
use opts_core::formats::map::{MapTrafficRule, RuleKind as ParserKind};

/// The parser's kind of a rule type name, in this module's enum.
fn parser_kind(rule_type: &str) -> Option<MapRuleKind> {
    let rule = MapTrafficRule {
        owner: None,
        path_index: 0,
        rule_type: rule_type.to_string(),
        value: 0.0,
        flag: 0,
    };
    rule.kind().map(|k| match k {
        ParserKind::TrafficDensity => MapRuleKind::TrafficDensity,
        ParserKind::SpeedLimit => MapRuleKind::SpeedLimit,
        ParserKind::Priority => MapRuleKind::Priority,
        ParserKind::Trucks => MapRuleKind::Trucks,
        ParserKind::OvertakingProhibited => MapRuleKind::OvertakingProhibited,
        ParserKind::Bus => MapRuleKind::Bus,
        ParserKind::NoCars => MapRuleKind::NoCars,
    })
}

#[test]
fn the_rule_kind_table_is_the_parsers_for_every_name() {
    let names = [
        "trafficdensity",
        "TrafficDensity",
        "speedlimit",
        "SPEEDLIMIT",
        "priority",
        "trucks",
        "overtaking_prohib",
        "Overtaking_Prohib",
        "bus",
        "no_cars",
        "NO_CARS",
        "unknown_rule",
        "",
    ];
    for name in names {
        assert_eq!(
            kind_of(name),
            parser_kind(name),
            "rule type {name:?} maps to a different kind than the parser"
        );
    }
    assert_eq!(kind_of("no_cars"), Some(MapRuleKind::NoCars));
    assert_eq!(kind_of("unknown_rule"), None);
}
