//! The 10 Hz mini-map redraw, caption update, and viewpoint-panel avoidance systems.

use super::*;
mod avoid;
mod caption;
mod course;
mod inputs;
mod render;
mod view;

use course::follow_course;
use inputs::{
    course_overlay, gather_scene, marker_pixels, road_lines, route_overlay, RouteOverlay,
};
use render::{look_colors, look_course_color, record, upload};
use view::choose_view;

pub use avoid::avoid_viewpoint_panel;
pub use caption::update_caption;
pub(in crate::hud::minimap) use inputs::bus_overlay;

/// What the map is centred on and the markers on it, in OMSI metres.
#[derive(Debug, Clone, Default)]
pub struct Scene {
    /// The centre (the active vehicle, else the camera).
    pub centre: Option<DVec2>,
    /// Compass heading (radians) of the centre.
    pub heading: f32,
    /// All markers: (position, heading, active).
    pub markers: Vec<(DVec2, f32, bool)>,
}

/// The route's overlay (its lines, stops and scheduled vehicles) and the course's lines, in map
/// pixels. The route is laid out first, as the redraw always did.
fn overlay_layers(
    state: &mut MiniMapState,
    (traffic, route, scheduled): (
        Option<&TrafficState>,
        Option<&crate::hud::route_path::PlayerRoutePath>,
        Option<&crate::hud::route_path::ScheduledVehicles>,
    ),
    (pose, (centre, min_chord, radius_m)): (Option<(DVec2, f32)>, (DVec2, f64, f64)),
) -> (RouteOverlay, Vec<MapLine>, Vec<(Vec2, f32)>) {
    let course = follow_course(state, traffic.map(|t| t.lane_graph()), route, pose);
    (
        route_overlay(route, scheduled, centre, min_chord),
        course_overlay(&course, centre, min_chord),
        bus_overlay(scheduled, centre, radius_m),
    )
}

/// Redraws the map at most 10 times per second.
pub fn redraw(
    time: Res<Time<Real>>,
    mut state: ResMut<MiniMapState>,
    mut texture: super::params::MiniTexture,
    look: super::params::MapLook,
    poses: super::params::MapPoses,
    sources: super::params::MiniSources,
) {
    state.since += time.delta_secs();
    if !state.config.enabled || state.since < UPDATE_INTERVAL.as_secs_f32() {
        return;
    }
    let (Some(canvas), Some(handle)) = (texture.canvas.0.as_mut(), texture.handle.0.as_ref())
    else {
        return;
    };
    let started = std::time::Instant::now();
    let tick_dt = std::mem::take(&mut state.since);

    let (scene, has_player) = gather_scene(&poses.vehicles, &poses.cameras);
    let Some(centre) = scene.centre else {
        return;
    };

    let view = choose_view(
        &mut state,
        (centre, scene.heading),
        has_player,
        sources.hud.as_deref(),
        tick_dt,
    );
    let px_per_m = f64::from(canvas.size) / 2.0 / f64::from(view.radius_m);
    let min_chord = 3.0 / px_per_m;
    let lines = road_lines(
        (sources.traffic.as_deref(), sources.fixture.as_deref()),
        centre,
        (f64::from(view.radius_m), min_chord),
    );
    let markers = marker_pixels(&scene.markers, centre);
    let pose = (
        has_player.then_some((centre, scene.heading)),
        (centre, min_chord, f64::from(view.radius_m)),
    );
    let ((route_lines, route_stops, scheduled_px), course_px, buses_px) = overlay_layers(
        &mut state,
        (
            sources.traffic.as_deref(),
            sources.route.as_deref(),
            sources.scheduled.as_deref(),
        ),
        pose,
    );
    raster::render_course(
        canvas,
        view,
        &lines,
        (
            MapRoute {
                lines: &route_lines,
                stops: &route_stops,
                vehicles: &scheduled_px,
                buses: &buses_px,
            },
            MapCourse {
                lines: &course_px,
                color: look_course_color(&look),
            },
        ),
        &markers,
        &look_colors(&look),
        (canvas.size as f32 / 176.0, true),
    );
    upload(&mut texture.images, handle, canvas);
    record(
        &mut state,
        started,
        (lines.len(), markers.len()),
        (centre, view.up_heading),
    );
}
