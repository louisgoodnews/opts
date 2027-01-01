//! *Reset on the road*: puts a session vehicle on the nearest road lane under it, along the
//! lane, at rest. For a bus that has been turned, pushed off the road or got stuck; the spawn
//! point stays as it was (that is [`super::ops::respawn`]).

use bevy::prelude::*;
use opts_bevy::VehicleController;
use opts_traffic::LaneKind;

use super::ops::{local_to_abs, respawn_at, OpError};
use super::registry::{SessionVehicles, SpawnPoint, VehicleId};
use crate::in_game::omsi_world::TrafficState;

/// A lane counts as the vehicle's own when it runs within this angle of its heading (rad); the
/// nearest such lane is taken first.
const SAME_WAY_RAD: f64 = 45.0 * std::f64::consts::PI / 180.0;
/// … unless the nearest lane in any direction is nearer by more than this (m).
const SAME_WAY_PREFERENCE_M: f64 = 6.0;
/// Lanes farther than this from the vehicle are not considered (m).
const SEARCH_M: f64 = 60.0;

/// The nearest road lane place to `at` (session frame) for a vehicle heading `heading` (compass
/// radians): the point and the heading along the lane. A lane that runs the vehicle's way wins;
/// otherwise a lane the other way is taken and the vehicle keeps facing as it did.
#[must_use]
pub fn road_place(
    graph: &opts_traffic::LaneGraph,
    at: Vec2,
    heading: f32,
) -> Option<(bevy::math::DVec2, f64)> {
    let point = at.as_dvec2();
    let heading = f64::from(heading);
    let is_road = |l: &opts_traffic::graph::Lane| l.kind == LaneKind::Road;
    let any = graph.nearest_place(point, heading, std::f64::consts::PI, SEARCH_M, is_road)?;
    let same = graph.nearest_place(point, heading, SAME_WAY_RAD, SEARCH_M, is_road);
    // A lane that runs the vehicle's way wins unless another one is much nearer.
    let (lane, s, _) = same
        .filter(|s| s.2 <= any.2 + SAME_WAY_PREFERENCE_M)
        .unwrap_or(any);
    let lane = graph.lane(lane)?;
    let along = lane.geometry.heading_at(s);
    let mut diff = (along - heading).rem_euclid(std::f64::consts::TAU);
    if diff > std::f64::consts::PI {
        diff = std::f64::consts::TAU - diff;
    }
    // Keep the way the vehicle faced: against the lane, face against it.
    let facing = if diff <= std::f64::consts::FRAC_PI_2 {
        along
    } else {
        along + std::f64::consts::PI
    };
    Some((lane.geometry.point_at(s), facing))
}

/// Puts the vehicle on the nearest road lane under it, at rest.
///
/// # Errors
/// The vehicle does not exist or is not in the world, or no road lane is within 60 m.
pub fn reset_on_road(world: &mut World, id: VehicleId) -> Result<(), OpError> {
    let entity = world
        .resource::<SessionVehicles>()
        .get(id)
        .and_then(|r| r.entity)
        .ok_or_else(|| OpError::NotReady(format!("session vehicle {id} is not in the world")))?;
    let (position, heading, z) = world
        .get::<VehicleController>(entity)
        .map(|c| {
            (
                c.sim.chassis.position,
                c.sim.chassis.heading_rad,
                c.sim.chassis.elevation_z,
            )
        })
        .ok_or_else(|| OpError::NotReady(format!("session vehicle {id} has no simulation")))?;
    let place = world
        .get_resource::<TrafficState>()
        .and_then(|t| road_place(t.lane_graph(), position, heading))
        .ok_or_else(|| OpError::NotReady("no road lane within 60 m of the vehicle".into()))?;
    let local = Vec2::new(place.0.x as f32, place.0.y as f32);
    let (x, y) = local_to_abs(world, local);
    respawn_at(
        world,
        id,
        SpawnPoint {
            x,
            y,
            z: f64::from(z),
            heading_deg: place.1.to_degrees(),
        },
    )
}

#[cfg(test)]
#[path = "road_reset/tests/unit.rs"]
mod tests;
