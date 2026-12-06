//! Animations of a mesh (`[newanim]`).

use opts_model::model_cfg::{AnimActionRecord, ModelAnimRecord};
use opts_omsi::formats::vehicles::model::{AnimAction, ModelAnim};

/// A variable-driven action.
pub(super) fn action(a: &AnimAction) -> AnimActionRecord {
    AnimActionRecord {
        variable: a.variable.clone(),
        factor: a.factor,
    }
}

/// An animation.
pub(super) fn anim(a: &ModelAnim) -> ModelAnimRecord {
    ModelAnimRecord {
        origin_trans: a.origin_trans.map(|v| v.to_array()),
        origin_rot: a.origin_rot.to_array(),
        origin_from_mesh: a.origin_from_mesh,
        anim_rot: a.anim_rot.as_ref().map(action),
        anim_trans: a.anim_trans.as_ref().map(action),
        delay: a.delay,
        maxspeed: a.maxspeed,
        offset: a.offset,
        anim_val: a.anim_val.clone(),
        anim_maxval: a.anim_maxval,
        unknown_properties: a.unknown_properties.clone(),
    }
}
