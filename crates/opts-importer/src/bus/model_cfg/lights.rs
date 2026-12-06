//! Lights and smoke of a model configuration: interior lights, spotlights and smoke emitters. The
//! light effects are copied by [`crate::scenery::light_from_sco`].

use opts_model::model_cfg::{InteriorLightRecord, SmokeRecord, SpotlightRecord};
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

/// A smoke emitter.
pub(super) fn smoke(s: &SmokeEmitter) -> SmokeRecord {
    SmokeRecord {
        pos: s.pos.to_array(),
        dir: s.dir.to_array(),
        variable: s.variable.clone(),
        freq_variable: s.freq_variable.clone(),
    }
}
