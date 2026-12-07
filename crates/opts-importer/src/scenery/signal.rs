//! Traffic-light groups of a scenery object (`[traffic_light_group]`), copied from the parser's
//! `ScoTrafficLightGroup` field by field, and back (R3: the period is the parser's own value,
//! copied, never re-derived; the back copy rebuilds the parser's value exactly).

use opts_model::{TrafficLightGroupRecord, TrafficPhaseRecord, TrafficProgramRecord};
use opts_omsi::formats::scenery::{ScoPhase, ScoTrafficLightGroup, ScoTrafficLightProgram};

/// One traffic-light group, copied field by field; `period_sec` is the parser's `period_sec()`.
#[must_use]
pub fn signal_group_from_sco(g: &ScoTrafficLightGroup) -> TrafficLightGroupRecord {
    TrafficLightGroupRecord {
        cycle_time_sec: g.cycle_time_sec,
        period_sec: g.period_sec(),
        programs: g.programs.iter().map(program_from_sco).collect(),
    }
}

/// The parser's group rebuilt from its record (the period is recomputed by the parser on use, so
/// the rebuilt value holds only the parser's stored fields).
#[must_use]
pub fn parsed_signal_group(g: &TrafficLightGroupRecord) -> ScoTrafficLightGroup {
    ScoTrafficLightGroup {
        cycle_time_sec: g.cycle_time_sec,
        programs: g.programs.iter().map(parsed_program).collect(),
    }
}

/// One signal program, copied field by field.
fn program_from_sco(p: &ScoTrafficLightProgram) -> TrafficProgramRecord {
    TrafficProgramRecord {
        name: p.name.clone(),
        phases: p
            .phases
            .iter()
            .map(|ph| TrafficPhaseRecord {
                state: ph.state,
                duration_sec: ph.duration_sec,
            })
            .collect(),
        approach_distance_m: p.approach_distance_m,
    }
}

/// The parser's program rebuilt from its record.
fn parsed_program(p: &TrafficProgramRecord) -> ScoTrafficLightProgram {
    ScoTrafficLightProgram {
        name: p.name.clone(),
        phases: p
            .phases
            .iter()
            .map(|ph| ScoPhase {
                state: ph.state,
                duration_sec: ph.duration_sec,
            })
            .collect(),
        approach_distance_m: p.approach_distance_m,
    }
}
