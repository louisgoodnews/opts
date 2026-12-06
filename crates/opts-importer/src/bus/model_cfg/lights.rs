//! Lights and smoke of a model configuration: interior lights, spotlights, light effects and
//! smoke emitters.

use opts_model::model_cfg::{InteriorLightRecord, LightEffectRecord, SmokeRecord, SpotlightRecord};
use opts_omsi::formats::scenery::ScoLight;
use opts_omsi::formats::vehicles::model::{InteriorLight, SmokeEmitter, Spotlight};

/// An interior light.
pub(super) fn interior(l: &InteriorLight) -> InteriorLightRecord {
    InteriorLightRecord {
        variable: l.variable.clone(),
        range: l.range,
        color_rgb: l.color_rgb,
        pos: l.pos.to_array(),
    }
}

/// A spotlight.
pub(super) fn spot(s: &Spotlight) -> SpotlightRecord {
    SpotlightRecord {
        pos: s.pos.to_array(),
        dir: s.dir.to_array(),
        color_rgb: s.color_rgb,
        range: s.range,
        inner_cone: s.inner_cone,
        outer_cone: s.outer_cone,
    }
}

/// A light effect, copied as its raw fields (opaque until S4).
pub(super) fn light_effect(l: &ScoLight) -> LightEffectRecord {
    LightEffectRecord {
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

/// A smoke emitter.
pub(super) fn smoke(s: &SmokeEmitter) -> SmokeRecord {
    SmokeRecord {
        pos: s.pos.to_array(),
        dir: s.dir.to_array(),
        variable: s.variable.clone(),
        freq_variable: s.freq_variable.clone(),
    }
}
