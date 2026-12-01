//! Moving traffic vehicles and their script variables.

use bevy::ecs::system::SystemParam;

use super::ai_script::timing::Window;
use super::*;

mod ai_vars;
mod debug;
mod lamp_log;

pub use ai_vars::update_ai_variables;
use debug::log_obstacles;

/// A scheduled vehicle follows its run farther than ordinary traffic stays (m), so a bus the
/// player watched drive off does not vanish at the edge of the traffic disc.
const SCHEDULED_DESPAWN_M: f32 = 700.0;
/// A scheduled vehicle is removed this long (s) after arriving at the last stop of its run ...
const RETIRE_AFTER_S: f64 = 8.0;
/// ... if it is at least this far (m) from the camera; nearer, it drives on and leaves like any
/// other vehicle.
const RETIRE_FAR_M: f64 = 80.0;

/// A scheduled vehicle that finished its run is removed when nobody is near enough to see it go.
fn retire_scheduled(
    state: &mut TrafficState,
    sched: &mut ScheduledTraffic,
    camera: &Query<&GlobalTransform, With<opts_bevy::MainCamera>>,
) {
    let now = state.world.clock();
    for id in sched.take_retired(now) {
        let near = state
            .world
            .agent(id)
            .and_then(|a| a.pose(state.world.graph()))
            .is_some_and(|(p, _)| {
                camera.single().is_ok_and(|c| {
                    let c = c.translation();
                    DVec2::new(f64::from(c.x), -f64::from(c.z)).distance(p) < RETIRE_FAR_M
                })
            });
        if !near {
            state.world.despawn(id);
        }
    }
}

/// Acts on the events of the traffic step: a stuck vehicle is logged, the schedule and the incident
/// queue take each event, and a scheduled vehicle at the last stop of its run is set to retire.
fn handle_events(
    state: &mut TrafficState,
    sched: &mut ScheduledTraffic,
    incidents: &mut super::IncidentQueue,
) {
    for e in state.world.drain_events() {
        if let opts_traffic::TrafficEvent::Stuck { id, lane } = e {
            tracing::warn!(id = id.0, lane = lane.0, "AI vehicle stuck, despawned");
        }
        sched.on_event(&e);
        incidents.on_event(&e);
        // A scheduled vehicle at the last stop of its run is removed shortly after, when nobody
        // can see it go (see `RETIRE_FAR_M`); in view it drives on as ordinary traffic.
        if let opts_traffic::TrafficEvent::ArrivedAtStop { id, clock, .. } = e {
            if state.world.agent(id).is_some_and(|a| a.stops.len() == 1) {
                sched.finish_at(id, clock, RETIRE_AFTER_S);
            }
        }
    }
}

/// The traffic state, its schedule and its incident queue, grouped to keep [`move_traffic`] within
/// Bevy's parameter limit.
#[derive(SystemParam)]
pub struct TrafficMoveParams<'w> {
    state: ResMut<'w, TrafficState>,
    sched: ResMut<'w, ScheduledTraffic>,
    incidents: ResMut<'w, super::IncidentQueue>,
}

/// Steps the agents by `dt` seconds, in sub-steps, and records the time the step took.
fn step_agents(
    state: &mut TrafficState,
    weather: &crate::ai_weather::AiWeather,
    dt: f64,
    timing: &mut Window,
) {
    // The lights follow the session's time of day.
    if let Some(e) = &weather.env {
        state.world.set_clock(e.seconds_of_day());
    }
    weather.sync_traffic(&mut state.world);
    // Sub-steps of at most 0.1 s keep the car-following law stable.
    let steps = (dt / 0.1).ceil().max(1.0);
    let started = std::time::Instant::now();
    for _ in 0..steps as usize {
        state.world.step(dt / steps);
    }
    let ms = started.elapsed().as_secs_f64() * 1000.0;
    timing.record(
        "world",
        ms,
        u32::try_from(state.world.agents().len()).unwrap_or(u32::MAX),
    );
}

/// Steps the agents, places the vehicle models and removes finished or distant ones.
pub fn move_traffic(
    time: Res<Time>,
    mut commands: Commands,
    weather: crate::ai_weather::AiWeather,
    traffic: TrafficMoveParams,
    camera: Query<&GlobalTransform, With<opts_bevy::MainCamera>>,
    mut vehicles: Query<(
        Entity,
        &mut TrafficVehicle,
        &mut Transform,
        &mut Visibility,
        Option<&TrafficChain>,
    )>,
    mut timing: Local<Window>,
) {
    let TrafficMoveParams {
        mut state,
        mut sched,
        mut incidents,
    } = traffic;
    let dt = f64::from(time.delta_secs().min(0.2));
    step_agents(&mut state, &weather, dt, &mut timing);
    handle_events(&mut state, &mut sched, &mut incidents);
    retire_scheduled(&mut state, &mut sched, &camera);
    log_obstacles(&state.world);
    let cam = camera.single().ok().map(GlobalTransform::translation);
    let mut far = Vec::new();
    for (entity, mut v, mut transform, mut visibility, chain) in &mut vehicles {
        let graph = state.world.graph();
        let pose = state.world.agent(v.id).and_then(|a| {
            let (_, h) = a.pose(graph)?;
            let (rear_z, pitch) = a.ground_pose(graph)?;
            Some((a.rear_axle, h, rear_z, pitch))
        });
        let Some((rear, heading, z, pitch)) = pose else {
            despawn_chain(&mut commands, entity, chain);
            continue;
        };
        // The body lies along the axles; the model origin sits `rear_axle_y` from the rear axle.
        let dir = DVec2::new(heading.sin(), heading.cos());
        let origin = rear - dir * f64::from(v.rear_axle_y);
        let height = z as f32 + v.delta_height;
        let bevy = omsi_to_bevy_pos(Vec3::new(origin.x as f32, origin.y as f32, height));
        let limit = if sched.run_of(v.id).is_some() {
            SCHEDULED_DESPAWN_M
        } else {
            DESPAWN_M
        };
        if cam.is_some_and(|c| c.distance(bevy) > limit) {
            far.push(v.id);
            despawn_chain(&mut commands, entity, chain);
            continue;
        }
        (v.origin, v.heading, v.height) = (origin, heading, height);
        transform.translation = bevy;
        transform.rotation = omsi_euler_to_bevy_quat(
            -(heading.to_degrees() as f32),
            pitch.to_degrees() as f32,
            0.0,
        );
        if *visibility != Visibility::Inherited {
            *visibility = Visibility::Inherited;
        }
    }
    for id in far {
        state.world.despawn(id);
    }
}
