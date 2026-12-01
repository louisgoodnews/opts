//! Scheduled AI buses on the full-size map: only the buses in view, drawn as dots with the arrow
//! inside, trains kept as arrows, and the redraw following the buses as they move.

use bevy::math::{DVec2, Vec2};
use opts_traffic::AgentId;
use opts_world_load::traffic::{RunRef, ScheduledBus};

use super::super::buses::{bus_pixels, with_buses};
use super::super::inputs::route_overlay;
use super::super::pacing::redraw_due;
use super::super::render::draw_scene;
use crate::hud::fullmap::overview::OverviewRoads;
use crate::hud::fullmap::state::FullMapState;
use crate::hud::fullmap::viewport::Viewport;
use crate::hud::minimap::{colors_of, Canvas};
use crate::hud::route_path::{PlayerRoutePath, ScheduledVehicles};
use opts_gui::theme::InstrumentTokens;

fn bus_at(x: f64, y: f64, heading: f64) -> ScheduledBus {
    ScheduledBus {
        id: AgentId(1),
        run: RunRef {
            line_file: "5".into(),
            tour: 0,
            run: 0,
        },
        position: [x, y],
        heading,
        line: "5".into(),
        destination: "Zentrum".into(),
        course: Vec::new(),
        next_stop: 0,
    }
}

fn scheduled(buses: Vec<ScheduledBus>, trains: Vec<(DVec2, f32)>) -> ScheduledVehicles {
    let mut s = ScheduledVehicles::default();
    s.buses = buses;
    s.trains = trains;
    s
}

#[test]
fn only_the_buses_in_view_are_kept_with_their_heading() {
    let sched = scheduled(
        vec![bus_at(30.0, 40.0, 0.5), bus_at(300.0, 0.0, 1.0)],
        Vec::new(),
    );
    let out = bus_pixels(&sched, DVec2::new(10.0, 0.0), 100.0);
    assert_eq!(out.len(), 1, "the bus 290 m away is outside the view");
    assert_eq!(out[0].0, Vec2::new(20.0, 40.0), "metres from the centre");
    assert!((out[0].1 - 0.5).abs() < 1e-6);
}

#[test]
fn the_view_is_the_square_the_canvas_shows_not_a_circle() {
    // 95 m east and 95 m north is 134 m away: inside the square of half-side 100 m, outside the
    // circle of radius 100 m. The canvas shows the square, so the bus is drawn.
    let sched = scheduled(
        vec![bus_at(95.0, 95.0, 0.0), bus_at(101.0, 0.0, 0.0)],
        Vec::new(),
    );
    let out = bus_pixels(&sched, DVec2::ZERO, 100.0);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].0, Vec2::new(95.0, 95.0));
}

#[test]
fn the_trains_stay_arrows_and_are_not_among_the_buses() {
    let sched = scheduled(
        vec![bus_at(5.0, 5.0, 0.0)],
        vec![(DVec2::new(7.0, 7.0), 1.0)],
    );
    let (_, _, trains) = route_overlay(&PlayerRoutePath::default(), &sched, DVec2::ZERO, 0.0);
    assert_eq!(trains, vec![(Vec2::new(7.0, 7.0), 1.0)]);
    assert_eq!(bus_pixels(&sched, DVec2::ZERO, 100.0).len(), 1);
}

#[test]
fn the_full_map_draws_a_bus_in_view_as_a_route_coloured_dot() {
    let colors = colors_of(&InstrumentTokens::default().day);
    let mut canvas = Canvas::new(176, colors.ground);
    let viewport = Viewport::new(DVec2::new(1000.0, 2000.0), 500.0);
    let screen = Vec2::new(176.0, 176.0);
    let sched = scheduled(vec![bus_at(1000.0, 2000.0, 0.0)], Vec::new());
    draw_scene(
        &mut canvas,
        (viewport, screen),
        (None, None),
        (
            &OverviewRoads::default(),
            &PlayerRoutePath::default(),
            &sched,
        ),
        (&[], &colors),
    );
    assert_eq!(
        canvas.get(91, 88),
        colors.route,
        "the dot, beside the arrow"
    );
    assert_eq!(
        canvas.get(88, 88),
        colors.ground,
        "the arrow inside the dot"
    );
}

#[test]
fn the_redraw_follows_a_bus_that_moves_and_ignores_one_that_stays() {
    let markers = [(DVec2::ZERO, 0.0, true)];
    let before = with_buses(
        &markers,
        &scheduled(vec![bus_at(5.0, 5.0, 0.0)], Vec::new()),
    );
    assert_eq!(before.len(), 2, "the marker, then the bus");
    assert_eq!(before[1], (DVec2::new(5.0, 5.0), 0.0, false));

    let mut state = FullMapState::default();
    state.drawn = Some((state.viewport, before.clone()));
    state.since = 0.2;
    let same = with_buses(
        &markers,
        &scheduled(vec![bus_at(5.0, 5.0, 0.0)], Vec::new()),
    );
    assert!(!redraw_due(&state, 0, false, &same), "nothing moved");
    let moved = with_buses(
        &markers,
        &scheduled(vec![bus_at(6.0, 5.0, 0.0)], Vec::new()),
    );
    assert!(redraw_due(&state, 0, false, &moved), "the bus moved 1 m");
}
