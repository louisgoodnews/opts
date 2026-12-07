//! Converts parsed OMSI data into the plain inputs of `opts-traffic` (the composition root's job,
//! ADR-0014 amendment and decision 0055). Field by field: no value is changed on the way.

use opts_core::formats::scenery::{ScoPath, ScoTrafficLightGroup, SplinePath};
use opts_model::SplinePathRecord;
use opts_traffic::input::{
    LightGroupInput, LightPhaseInput, LightProgramInput, ScoPathInput, SplinePathInput,
};

mod scenery;
mod tile;
mod trip;

/// The spline record of the bytes of a `.sli` file, for readers outside the job (the overview).
pub use opts_importer::spline::spline_from_bytes as spline_record_from_bytes;
pub use scenery::{
    scenery_input, scenery_input_from_bytes, scenery_input_from_record, SceneryInput,
};
pub use tile::tile_input;
pub use trip::{trip_input, OmsiTables};

#[cfg(test)]
mod scenery_tests;
#[cfg(test)]
mod tile_tests;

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

/// The `[path]` records of a spline record: the same fields as [`spline_paths`].
#[must_use]
pub fn spline_record_paths(paths: &[SplinePathRecord]) -> Vec<SplinePathInput> {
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
