//! A `.sco` scenery object as the traffic and the overview read it, converted once per file.

use glam::Vec3;
use opts_core::formats::scenery::SceneryObject;
use opts_model::{ScenePathRecord, SceneryRecord, TrafficLightGroupRecord};
use opts_traffic::input::{LightGroupInput, LightPhaseInput, LightProgramInput, ScoPathInput};

use super::{light_groups, sco_paths};

/// The parts of a `.sco` object the traffic and the overview read.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneryInput {
    /// The `[path]` records.
    pub paths: Vec<ScoPathInput>,
    /// The traffic-light groups.
    pub lights: Vec<LightGroupInput>,
    /// Whether the object is stored at absolute height (its base is not raised by the terrain).
    pub absolute_height: bool,
    /// Whether the object is a bus stop.
    pub bus_stop: bool,
}

/// The traffic and overview parts of a parsed `.sco` object.
#[must_use]
pub fn scenery_input(sco: &SceneryObject) -> SceneryInput {
    SceneryInput {
        paths: sco_paths(&sco.paths),
        lights: light_groups(&sco.traffic_light_groups),
        absolute_height: sco.has_absolute_height(),
        bus_stop: sco.bus_stop,
    }
}

/// The traffic and overview parts of a scenery record: the same values as [`scenery_input`] gives
/// on the parsed object (the record carries the parser's copied fields, R3).
#[must_use]
pub fn scenery_input_from_record(rec: &SceneryRecord) -> SceneryInput {
    SceneryInput {
        paths: record_paths(&rec.paths),
        lights: record_light_groups(&rec.traffic_light_groups),
        absolute_height: rec.has_absolute_height(),
        bus_stop: rec.bus_stop,
    }
}

/// The `[path]` records of a scenery record, as [`sco_paths`] reads them from the parser.
fn record_paths(paths: &[ScenePathRecord]) -> Vec<ScoPathInput> {
    paths
        .iter()
        .map(|p| ScoPathInput {
            start: Vec3::from_array(p.start),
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

/// The traffic-light groups of a scenery record, as [`light_groups`] reads them from the parser.
fn record_light_groups(groups: &[TrafficLightGroupRecord]) -> Vec<LightGroupInput> {
    groups
        .iter()
        .map(|g| LightGroupInput {
            period_sec: g.period_sec,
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

/// The traffic and overview parts of a `.sco` file's bytes, read through the scenery record;
/// `None` when the bytes do not parse.
#[must_use]
pub fn scenery_input_from_bytes(bytes: &[u8]) -> Option<SceneryInput> {
    opts_importer::scenery::scenery_from_bytes(bytes)
        .ok()
        .map(|r| scenery_input_from_record(&r))
}
