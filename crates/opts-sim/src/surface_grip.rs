//! Road grip in weather (M-0117): the friction coefficient of the tyres on the road surface from
//! its wetness, the snow lying on it and ice. Pure numbers with no engine dependency: the host
//! maps the weather state (the `Wetness` resource, snow cover, ice) into the inputs and writes the
//! result into [`VehicleSimulation::road_friction`](crate::vehicle::VehicleSimulation).
//!
//! The coefficients are handbook values for tyres on asphalt, wet asphalt, packed snow and ice,
//! each with an uncertainty of about ±0.1 (❓ in `docs/src/architecture/weather.md`, section 10).

use crate::vehicle::ROAD_FRICTION;

/// Dry asphalt: the vehicle's own [`ROAD_FRICTION`].
pub const MU_DRY: f32 = ROAD_FRICTION;
/// Wet asphalt ❓.
pub const MU_WET: f32 = 0.55;
/// Packed snow ❓.
pub const MU_SNOW: f32 = 0.25;
/// Ice ❓.
pub const MU_ICE: f32 = 0.10;
/// Largest change of the friction coefficient per second (1/s). A step from dry to packed snow
/// (0.6) takes 1.2 s, so the grip follows a weather change within the 2 s of M-0117.
pub const MAX_RATE_PER_S: f32 = 0.5;

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Friction coefficient of a road surface: `wetness` (0..=1, the `Wetness` resource), `snow`
/// (cover 0..=1) and `ice` (0..=1). Each input blends the coefficient towards its own value, the
/// snow over the wet surface and the ice over the snow; out-of-range inputs are clamped.
pub fn coefficient(wetness: f32, snow: f32, ice: f32) -> f32 {
    let wet = lerp(MU_DRY, MU_WET, wetness.clamp(0.0, 1.0));
    let snowy = lerp(wet, MU_SNOW, snow.clamp(0.0, 1.0));
    lerp(snowy, MU_ICE, ice.clamp(0.0, 1.0))
}

/// Moves `current` towards `target` by at most [`MAX_RATE_PER_S`] times `dt` (s), so that the
/// grip never jumps within a step.
pub fn approach(current: f32, target: f32, dt: f32) -> f32 {
    let max_step = MAX_RATE_PER_S * dt.max(0.0);
    current + (target - current).clamp(-max_step, max_step)
}

#[cfg(test)]
#[path = "surface_grip/tests/unit.rs"]
mod tests;
