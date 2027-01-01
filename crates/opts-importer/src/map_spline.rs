//! Spline instances and density curves of a map (M-0177 S6): copies the placed-spline fields of
//! the tile parser and the density curve of `unsched_trafficdens.txt` into the native records.

use opts_model::{DensityProfileRecord, MapSplineInstanceRecord};
use opts_omsi::formats::map::{DensityProfile, MapSplineInstance};

/// Copies one parsed placed spline into the record, field by field (no value is changed).
#[must_use]
pub fn spline_instance_from(s: &MapSplineInstance) -> MapSplineInstanceRecord {
    MapSplineInstanceRecord {
        flag: s.flag,
        sli_file: s.sli_file.clone(),
        id_code: s.id_code,
        conn_id_1: s.conn_id_1,
        conn_id_2: s.conn_id_2,
        position: [s.position.x, s.position.y, s.position.z],
        heading_deg: s.heading_deg,
        length_m: s.length_m,
        radius_m: s.radius_m,
        gradient_start: s.gradient_start,
        gradient_end: s.gradient_end,
        has_height_profile: s.has_height_profile,
        mirrored: s.mirrored,
        raw_params: s.raw_params.clone(),
    }
}

/// Copies one placed-spline record back into the parser's type, field by field, for the callers
/// that still take `MapSplineInstance` (the `opts-attachments` pinned API, S7c2c). Lossless: the
/// round trip returns the parser value.
#[must_use]
pub fn spline_instance_to(s: &MapSplineInstanceRecord) -> MapSplineInstance {
    let mut out = MapSplineInstance {
        flag: s.flag,
        sli_file: s.sli_file.clone(),
        id_code: s.id_code,
        conn_id_1: s.conn_id_1,
        conn_id_2: s.conn_id_2,
        position: Default::default(),
        heading_deg: s.heading_deg,
        length_m: s.length_m,
        radius_m: s.radius_m,
        gradient_start: s.gradient_start,
        gradient_end: s.gradient_end,
        has_height_profile: s.has_height_profile,
        mirrored: s.mirrored,
        raw_params: s.raw_params.clone(),
    };
    out.position.x = s.position[0];
    out.position.y = s.position[1];
    out.position.z = s.position[2];
    out
}

/// Copies one parsed density curve into the record.
#[must_use]
pub fn density_from(d: &DensityProfile) -> DensityProfileRecord {
    DensityProfileRecord {
        days: d.days,
        points: d.points.clone(),
    }
}

#[cfg(test)]
#[path = "map_spline/tests/unit.rs"]
mod tests;
