//! The scheduled vehicles for the maps: where each one of the timetable is.

use super::*;
use opts_bevy::SessionEnvironment;
use opts_world_load::traffic::ScheduledBus;

/// Where the scheduled vehicles are, for the maps.
#[derive(Resource, Default, Debug, Clone)]
pub struct ScheduledVehicles {
    /// World position (east, north) and compass heading of the scheduled AI buses and the trains
    /// (the full-size map and the control server read this).
    pub poses: Vec<(DVec2, f32)>,
    /// The scheduled AI buses with their line, destination and course (the mini map's dots).
    pub buses: Vec<ScheduledBus>,
    /// The trains alone: position and compass heading (the mini map's arrows).
    pub trains: Vec<(DVec2, f32)>,
    since: f32,
}

pub(super) fn update_scheduled_vehicles(
    time: Res<Time<Real>>,
    mut out: ResMut<ScheduledVehicles>,
    traffic: Option<Res<TrafficState>>,
    sched: Option<Res<crate::in_game::omsi_world::ScheduledTraffic>>,
    env: Option<Res<SessionEnvironment>>,
    trains: Query<&GlobalTransform, With<crate::in_game::omsi_world::ScheduledTrain>>,
) {
    out.since += time.delta_secs();
    if out.since < 0.2 {
        return;
    }
    out.since = 0.0;
    out.poses.clear();
    out.buses.clear();
    out.trains.clear();
    if let (Some(t), Some(s)) = (traffic, sched) {
        let now = env
            .as_deref()
            .map_or(0.0, SessionEnvironment::seconds_of_day);
        let buses = s.buses(&t.agent_poses(), now);
        out.poses.extend(
            buses
                .iter()
                .map(|b| (DVec2::from(b.position), b.heading as f32)),
        );
        out.buses = buses;
    }
    for gt in &trains {
        let (p, h) = crate::hud::minimap::pose_of(gt);
        out.trains.push((p, h));
        out.poses.push((p, h));
    }
}
