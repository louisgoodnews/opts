//! Traffic path lanes and spline arms of a scenery object, copied from the parser's `ScoPath` and
//! `ScoSplineHelper` field by field, and back (the back copy lets the crossing bend run the
//! parser's own algorithm on copies, R3).

use glam::Vec3;
use opts_model::{ScenePathRecord, SplineHelperRecord};
use opts_omsi::formats::scenery::{ScoPath, ScoSplineHelper};

/// One `[path]` lane, copied field by field.
#[must_use]
pub fn path_from_sco(p: &ScoPath) -> ScenePathRecord {
    ScenePathRecord {
        start: p.start.to_array(),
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
        approach_distance_m: p.approach_distance_m,
        switch_position: p.switch_position,
    }
}

/// One `[splinehelper]` arm, copied field by field.
#[must_use]
pub fn helper_from_sco(h: &ScoSplineHelper) -> SplineHelperRecord {
    SplineHelperRecord {
        profile_file: h.profile_file.clone(),
        position: h.position.to_array(),
        rotation_deg: h.rotation_deg,
        extra: h.extra.clone(),
    }
}

/// The parser's `ScoPath` holding the values of `p` (the inverse of [`path_from_sco`]).
#[must_use]
pub fn parsed_path(p: &ScenePathRecord) -> ScoPath {
    ScoPath {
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
        approach_distance_m: p.approach_distance_m,
        switch_position: p.switch_position,
    }
}

/// The parser's `ScoSplineHelper` holding the values of `h` (the inverse of [`helper_from_sco`]).
#[must_use]
pub fn parsed_helper(h: &SplineHelperRecord) -> ScoSplineHelper {
    ScoSplineHelper {
        profile_file: h.profile_file.clone(),
        position: Vec3::from_array(h.position),
        rotation_deg: h.rotation_deg,
        extra: h.extra.clone(),
    }
}
