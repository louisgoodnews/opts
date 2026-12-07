//! Converts parsed OMSI data into the plain inputs of `opts-traffic` (the composition root's job,
//! ADR-0014 amendment and decision 0055). Field by field: no value is changed on the way.

use crate::tile_parts::TileParts;
use opts_core::formats::map::{MapTrafficRule, RuleKind as OmsiRuleKind, RuleOwner as OmsiOwner};
use opts_core::formats::scenery::{ScoPath, ScoTrafficLightGroup, SplinePath};
use opts_traffic::input::{
    LightGroupInput, LightPhaseInput, LightProgramInput, ObjectInput, RuleInput, RuleKind,
    RuleOwner, ScoPathInput, SplineInput, SplinePathInput, TileInput,
};

mod scenery;
mod trip;

pub use scenery::{scenery_input, SceneryInput};
pub use trip::{trip_input, OmsiTables};

/// The splines, objects and traffic rules of a parsed tile.
#[must_use]
pub fn tile_input(tile: &TileParts) -> TileInput {
    TileInput {
        splines: tile
            .elements
            .splines
            .iter()
            .map(|s| SplineInput {
                sli_file: s.sli_file.clone(),
                id_code: s.id_code,
                position: s.position,
                heading_deg: s.heading_deg,
                length_m: s.length_m,
                radius_m: s.radius_m,
                gradient_start: s.gradient_start,
                gradient_end: s.gradient_end,
                mirrored: s.mirrored,
                rise: s.explicit_rise(),
            })
            .collect(),
        objects: tile
            .elements
            .objects
            .iter()
            .map(|o| ObjectInput {
                sco_file: o.sco_file.clone(),
                id_code: o.id_code,
                position: o.position,
                heading_deg: o.heading_deg,
            })
            .collect(),
        rules: tile.elements.rules.iter().map(rule_input).collect(),
    }
}

fn rule_input(r: &MapTrafficRule) -> RuleInput {
    RuleInput {
        owner: r.owner.map(owner_input),
        path_index: r.path_index,
        kind: r.kind().map(kind_input),
        value: r.value,
        flag: r.flag,
    }
}

fn owner_input(o: OmsiOwner) -> RuleOwner {
    match o {
        OmsiOwner::Spline { index, id_code } => RuleOwner::Spline { index, id_code },
        OmsiOwner::Object { index, id_code } => RuleOwner::Object { index, id_code },
    }
}

fn kind_input(k: OmsiRuleKind) -> RuleKind {
    match k {
        OmsiRuleKind::TrafficDensity => RuleKind::TrafficDensity,
        OmsiRuleKind::SpeedLimit => RuleKind::SpeedLimit,
        OmsiRuleKind::Priority => RuleKind::Priority,
        OmsiRuleKind::Trucks => RuleKind::Trucks,
        OmsiRuleKind::OvertakingProhibited => RuleKind::OvertakingProhibited,
        OmsiRuleKind::Bus => RuleKind::Bus,
        OmsiRuleKind::NoCars => RuleKind::NoCars,
    }
}

/// The `[path]` records of a `.sli` profile.
#[must_use]
pub fn spline_paths(paths: &[SplinePath]) -> Vec<SplinePathInput> {
    paths
        .iter()
        .map(|p| SplinePathInput {
            path_type: p.path_type,
            offset_x: p.offset_x,
            offset_z: p.offset_z,
            width: p.width,
            direction: p.direction,
        })
        .collect()
}

/// The `[path]` records of a `.sco` object.
#[must_use]
pub fn sco_paths(paths: &[ScoPath]) -> Vec<ScoPathInput> {
    paths
        .iter()
        .map(|p| ScoPathInput {
            start: p.start,
            heading_deg: p.heading_deg,
            radius_m: p.radius_m,
            length_m: p.length_m,
            slope_start: p.slope_start,
            slope_end: p.slope_end,
            path_type: p.path_type,
            width_m: p.width_m,
            direction: p.direction,
            extra: p.extra,
            traffic_light_index: p.traffic_light_index,
        })
        .collect()
}

/// The traffic-light groups of a `.sco` object.
#[must_use]
pub fn light_groups(groups: &[ScoTrafficLightGroup]) -> Vec<LightGroupInput> {
    groups
        .iter()
        .map(|g| LightGroupInput {
            period_sec: g.period_sec(),
            programs: g
                .programs
                .iter()
                .map(|p| LightProgramInput {
                    phases: p
                        .phases
                        .iter()
                        .map(|ph| LightPhaseInput {
                            state: ph.state,
                            duration_sec: ph.duration_sec,
                        })
                        .collect(),
                    approach_distance_m: p.approach_distance_m,
                })
                .collect(),
        })
        .collect()
}
