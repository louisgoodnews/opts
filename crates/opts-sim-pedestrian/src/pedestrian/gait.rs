//! Walking gait: joint angles from the walk phase and the `[walk_param]` of a character.
//!
//! One phase cycle (2π) is a *double step* of `stride_m` metres. The amplitudes are modelling
//! choices (OMSI's own animation is not documented): the thigh swing follows from the stride and
//! the leg length, the swing leg's knee flexes, arms swing against the legs scaled by
//! `armschwing`, the hips and the waist sway sideways by `walk_huefte` and `anim_walk_taille`.

use opts_model::WalkParamsRecord;

/// Joint angles (radians, positive = forward swing) and offsets of one gait sample.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Gait {
    /// Thigh swing `[left, right]`.
    pub thigh: [f32; 2],
    /// Knee flexion `[left, right]` (≥ 0, the shin folds backwards).
    pub knee: [f32; 2],
    /// Upper-arm swing `[left, right]` (opposite to the leg on the same side).
    pub arm: [f32; 2],
    /// Lateral hip offset (m, positive = towards the right).
    pub hip_shift: f32,
    /// Waist twist about the vertical axis (radians).
    pub waist_twist: f32,
    /// Vertical bob of the whole body (m, ≥ 0).
    pub bob: f32,
}

/// Maximum forward/backward thigh swing (rad) for a stride and leg length.
#[must_use]
pub fn thigh_amplitude(stride_m: f32, leg_m: f32) -> f32 {
    // Each step is half the stride: step = 2·L·sin(amplitude).
    (stride_m / (4.0 * leg_m.max(0.3))).clamp(0.0, 0.95).asin()
}

/// Gait at `phase` (radians, one cycle = one double step). `leg_m` is the hip height.
#[must_use]
pub fn gait(walk: &WalkParamsRecord, leg_m: f32, phase: f32) -> Gait {
    let a = thigh_amplitude(walk.stride_m, leg_m);
    let thigh = [a * phase.sin(), -a * phase.sin()];
    // The knee flexes while its leg swings forward (thigh velocity > 0), peaking mid-swing.
    let flex = |p: f32| 0.9 * p.cos().max(0.0).powi(2) * (p.sin().abs() + 0.35).min(1.0);
    let knee = [flex(phase), flex(phase + std::f32::consts::PI)];
    let arm_amp = 0.55 * walk.arm_swing.clamp(0.0, 1.5);
    Gait {
        thigh,
        knee,
        arm: [-arm_amp * phase.sin(), arm_amp * phase.sin()],
        hip_shift: 0.025 * walk.hip_sway * phase.sin(),
        waist_twist: 0.12 * walk.waist_sway * phase.sin() + 0.06 * phase.sin(),
        bob: 0.02 * (1.0 - (2.0 * phase).cos()) * 0.5,
    }
}

#[cfg(test)]
#[path = "gait/tests/unit.rs"]
mod tests;
