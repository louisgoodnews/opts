//! Scheduled AI buses on the mini map: a route-coloured dot with the heading arrow inside it, and
//! only the buses inside the visible radius.

use bevy::math::DVec2;
use opts_traffic::AgentId;
use opts_world_load::traffic::{RunRef, ScheduledBus};

use super::*;
use crate::hud::minimap::redraw::bus_overlay;
use crate::hud::route_path::ScheduledVehicles;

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

#[test]
fn a_scheduled_bus_is_a_route_coloured_dot_with_the_arrow_inside() {
    let c = colors();
    let mut canvas = Canvas::new(176, c.ground);
    let buses = [(Vec2::ZERO, 0.0)];
    raster::render_routed(
        &mut canvas,
        NORTH_UP,
        &[],
        MapRoute {
            buses: &buses,
            ..Default::default()
        },
        &[],
        &c,
        (1.0, false),
    );
    assert_eq!(canvas.get(91, 88), c.route, "the dot, beside the arrow");
    assert_eq!(canvas.get(88, 88), c.ground, "the arrow inside the dot");
    assert_eq!(
        canvas.get(96, 88),
        c.ground,
        "nothing beyond the dot's halo"
    );
}

#[test]
fn the_arrow_turns_with_the_heading() {
    let c = colors();
    // Heading east: the arrow's tip points right, so the arrow runs east of the centre.
    let buses = [(Vec2::ZERO, std::f32::consts::FRAC_PI_2)];
    let mut canvas = Canvas::new(176, c.ground);
    raster::render_routed(
        &mut canvas,
        NORTH_UP,
        &[],
        MapRoute {
            buses: &buses,
            ..Default::default()
        },
        &[],
        &c,
        (1.0, false),
    );
    assert_eq!(
        canvas.get(87, 88),
        c.ground,
        "the arrow runs east of the centre"
    );
    assert_eq!(
        canvas.get(84, 88),
        c.route,
        "the dot is still west of the arrow"
    );
}

#[test]
fn only_the_buses_inside_the_visible_radius_are_drawn_with_their_heading() {
    let mut sched = ScheduledVehicles::default();
    sched.buses = vec![bus_at(30.0, 40.0, 0.5), bus_at(300.0, 0.0, 1.0)];
    let out = bus_overlay(Some(&sched), DVec2::new(10.0, 0.0), 100.0);
    assert_eq!(out.len(), 1, "the bus 300 m away is outside the radius");
    assert_eq!(out[0].0, Vec2::new(20.0, 40.0), "metres from the centre");
    assert!((out[0].1 - 0.5).abs() < 1e-6);
    assert!(bus_overlay(None, DVec2::ZERO, 100.0).is_empty());
}
