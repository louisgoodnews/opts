//! Light effects of a scenery object: `[light_enh]` and `[light_enh_2]`, copied from the parser's
//! `ScoLight`. The same copy serves the lights of a vehicle model.

use opts_model::SceneryLightRecord;
use opts_omsi::formats::scenery::ScoLight;

/// One light effect of the parser, as the native record (the values are copied field by field).
#[must_use]
pub fn light_from_sco(l: &ScoLight) -> SceneryLightRecord {
    SceneryLightRecord {
        position: l.position.to_array(),
        direction: l.direction.to_array(),
        color: l.color,
        size_m: l.size_m,
        variable: l.variable.clone(),
        factor: l.factor,
        omni: l.omni,
        cone_inner_deg: l.cone_inner_deg,
        cone_outer_deg: l.cone_outer_deg,
        time_const_s: l.time_const_s,
        volumetric_cone: l.volumetric_cone,
        bitmap: l.bitmap.clone(),
        after_mesh: l.after_mesh,
        lod_threshold: l.lod_threshold,
    }
}

#[cfg(test)]
#[path = "light/tests/unit.rs"]
mod tests;
