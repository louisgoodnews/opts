//! The splines, objects and traffic rules of a tile as `opts-traffic` inputs (M-0177 S7c2e).
//! Reads the tile record; no value is changed on the way.

use crate::tile_parts::TileParts;
use glam::Vec3;
use opts_model::{MapTrafficRuleRecord, RuleOwnerRecord};
use opts_traffic::input::{ObjectInput, RuleInput, RuleKind, RuleOwner, SplineInput, TileInput};

/// The splines, objects and traffic rules of a parsed tile.
#[must_use]
pub fn tile_input(tile: &TileParts) -> TileInput {
    let record = &tile.record;
    TileInput {
        splines: record
            .splines
            .iter()
            .map(|s| SplineInput {
                sli_file: s.sli_file.clone(),
                id_code: s.id_code,
                position: Vec3::from_array(s.position),
                heading_deg: s.heading_deg,
                length_m: s.length_m,
                radius_m: s.radius_m,
                gradient_start: s.gradient_start,
                gradient_end: s.gradient_end,
                mirrored: s.mirrored,
                rise: s.explicit_rise(),
            })
            .collect(),
        objects: record
            .objects
            .iter()
            .map(|o| ObjectInput {
                sco_file: o.sco_file.clone(),
                id_code: o.id_code,
                position: Vec3::from_array(o.position),
                heading_deg: o.heading_deg,
            })
            .collect(),
        rules: record.rules.iter().map(rule_input).collect(),
    }
}

/// One traffic rule as `opts-traffic` reads it.
fn rule_input(r: &MapTrafficRuleRecord) -> RuleInput {
    RuleInput {
        owner: r.owner.map(owner_input),
        path_index: r.path_index,
        kind: kind_of(&r.rule_type).map(kind_input),
        value: r.value,
        flag: r.flag,
    }
}

/// The owner of a rule, field by field.
fn owner_input(o: RuleOwnerRecord) -> RuleOwner {
    match o {
        RuleOwnerRecord::Spline { index, id_code } => RuleOwner::Spline { index, id_code },
        RuleOwnerRecord::Object { index, id_code } => RuleOwner::Object { index, id_code },
    }
}

/// The kind of a rule's type name: the same table as the parser's `MapTrafficRule::kind`
/// (case-insensitive; `None` for an unknown name). A parity test pins the two.
#[must_use]
pub(super) fn kind_of(rule_type: &str) -> Option<MapRuleKind> {
    Some(match rule_type.to_ascii_lowercase().as_str() {
        "trafficdensity" => MapRuleKind::TrafficDensity,
        "speedlimit" => MapRuleKind::SpeedLimit,
        "priority" => MapRuleKind::Priority,
        "trucks" => MapRuleKind::Trucks,
        "overtaking_prohib" => MapRuleKind::OvertakingProhibited,
        "bus" => MapRuleKind::Bus,
        "no_cars" => MapRuleKind::NoCars,
        _ => return None,
    })
}

/// The rule kinds of a map tile, as the composition root maps them (the names of the parser's
/// `RuleKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MapRuleKind {
    TrafficDensity,
    SpeedLimit,
    Priority,
    Trucks,
    OvertakingProhibited,
    Bus,
    NoCars,
}

/// The `opts-traffic` kind of a rule kind.
fn kind_input(k: MapRuleKind) -> RuleKind {
    match k {
        MapRuleKind::TrafficDensity => RuleKind::TrafficDensity,
        MapRuleKind::SpeedLimit => RuleKind::SpeedLimit,
        MapRuleKind::Priority => RuleKind::Priority,
        MapRuleKind::Trucks => RuleKind::Trucks,
        MapRuleKind::OvertakingProhibited => RuleKind::OvertakingProhibited,
        MapRuleKind::Bus => RuleKind::Bus,
        MapRuleKind::NoCars => RuleKind::NoCars,
    }
}
