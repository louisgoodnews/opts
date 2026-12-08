//! Control protocol of the ground under the player's vehicle: `terrain.height` samples the game's
//! [`GroundIndex`] along the vehicle's heading, so the grade of the road under the vehicle can be
//! measured (the creep question of 2026-12-08, M-0073 follow-up).

use bevy::prelude::*;
use opts_bevy::control::state::{ControlRegistry, Outcome};
use opts_bevy::{PlayerVehicle, VehicleController};
use opts_cli::protocol::{code, RpcError};
use serde_json::{json, Value};

use crate::in_game::omsi_world::GroundIndex;

/// Default distance, in metres, sampled on each side of the vehicle.
const DEFAULT_SPAN_M: f32 = 20.0;
/// Spacing of the samples along the heading, in metres.
const STEP_M: f32 = 5.0;
/// Largest span accepted, in metres.
const MAX_SPAN_M: f32 = 200.0;

/// Registers `terrain.height`.
pub fn register(registry: &mut ControlRegistry) {
    registry.register("terrain.height", height);
}

/// Position, heading (radians) and elevation of the player's vehicle, or `None` without one.
fn player_pose(world: &mut World) -> Option<(Vec2, f32, f32)> {
    let mut q = world.query_filtered::<&VehicleController, With<PlayerVehicle>>();
    q.iter(world).next().map(|c| {
        let ch = &c.sim.chassis;
        (ch.position, ch.heading_rad, ch.elevation_z)
    })
}

/// Grade in percent between a height `back` metres behind and one `front` metres ahead (both
/// `span` from the vehicle), positive uphill along the heading; `None` when either is missing.
#[must_use]
pub fn grade_percent(back: Option<f32>, front: Option<f32>, span: f32) -> Option<f32> {
    match (back, front) {
        (Some(b), Some(f)) if span > 0.0 => Some((f - b) / (2.0 * span) * 100.0),
        _ => None,
    }
}

/// Ground heights of the index along the vehicle's heading, every [`STEP_M`] metres out to
/// `span` metres on each side, and the grade between the two ends (positive uphill).
fn height(world: &mut World, params: &Value) -> Outcome {
    let span = params
        .get("span")
        .and_then(Value::as_f64)
        .map_or(DEFAULT_SPAN_M, |v| v as f32)
        .clamp(STEP_M, MAX_SPAN_M);
    let Some((position, heading, elevation)) = player_pose(world) else {
        return Outcome::err(RpcError::new(
            code::NOT_READY,
            "there is no player vehicle (start a drive first)",
        ));
    };
    let Some(index) = world.get_resource::<GroundIndex>() else {
        return Outcome::err(RpcError::new(
            code::NOT_READY,
            "the ground index is not loaded yet",
        ));
    };
    let forward = Vec2::new(heading.sin(), heading.cos());
    let at = |d: f32| {
        let p = position + forward * d;
        index.height_at(p.x, p.y, elevation)
    };
    let steps = (span / STEP_M).round() as i32;
    let samples: Vec<Value> = (-steps..=steps)
        .map(|k| {
            let d = k as f32 * STEP_M;
            json!({ "offset_m": d, "height_m": at(d) })
        })
        .collect();
    let grade = grade_percent(at(-span), at(span), span);
    Outcome::ok(json!({
        "position": [position.x, position.y],
        "heading_deg": heading.to_degrees(),
        "elevation_z": elevation,
        "span_m": span,
        "height_here_m": at(0.0),
        "grade_percent": grade,
        "samples": samples,
    }))
}

#[cfg(test)]
mod tests {
    use super::grade_percent;

    #[test]
    fn a_rise_of_two_metres_over_forty_is_five_percent_uphill() {
        // 10 m behind, 12 m ahead, 20 m each side: 2 m over 40 m.
        let g = grade_percent(Some(10.0), Some(12.0), 20.0).expect("both ends are ground");
        assert!((g - 5.0).abs() < 1e-4, "grade {g}");
    }

    #[test]
    fn a_missing_end_gives_no_grade() {
        assert_eq!(grade_percent(None, Some(12.0), 20.0), None);
        assert_eq!(grade_percent(Some(10.0), None, 20.0), None);
    }
}
