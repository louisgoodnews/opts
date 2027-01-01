//! Unit tests of `opts-game/src/session_vehicles/road_reset.rs`.

use super::*;
use opts_traffic::{ConnectParams, LaneGraph, LaneSegment};

/// A road 100 m north from the origin and one 100 m east from (30, 0), 30 m apart.
fn graph() -> LaneGraph {
    let north = LaneSegment::straight(bevy::math::DVec2::ZERO, 0.0, 100.0, LaneKind::Road);
    let east = LaneSegment::straight(
        bevy::math::DVec2::new(30.0, 0.0),
        std::f64::consts::FRAC_PI_2,
        100.0,
        LaneKind::Road,
    );
    LaneGraph::build(&[north, east], &ConnectParams::default())
}

#[test]
fn a_bus_beside_a_road_goes_onto_the_lane_that_runs_its_way() {
    // 4 m east of the north road, facing north: the north lane, even though the east lane's
    // start is closer along the other axis.
    let (p, h) = road_place(&graph(), Vec2::new(4.0, 50.0), 0.0).expect("a lane");
    assert!(p.x.abs() < 0.01 && (p.y - 50.0).abs() < 1.5, "{p:?}");
    assert!(h.abs() < 0.01);
}

#[test]
fn a_bus_facing_against_the_lane_keeps_facing_against_it() {
    let (p, h) = road_place(&graph(), Vec2::new(2.0, 50.0), std::f32::consts::PI).expect("a lane");
    assert!(p.x.abs() < 0.01);
    assert!((h - std::f64::consts::PI).abs() < 0.01, "{h}");
}

#[test]
fn nothing_within_reach_is_none() {
    assert!(road_place(&graph(), Vec2::new(-500.0, -500.0), 0.0).is_none());
}
