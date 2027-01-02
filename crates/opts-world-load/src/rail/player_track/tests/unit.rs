//! Tests of the placement of a rail vehicle on its track.

use super::*;
use opts_sim::pedestrian::{FootLane, Travel};
use opts_sim::vehicle::chassis::ChassisState;

fn network_with_one_lane() -> PedestrianNet {
    let lane = FootLane::new(
        vec![Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0)],
        Travel::Both,
        2.0,
    )
    .expect("a two-point lane");
    let mut net = PedestrianNet::default();
    net.insert_tile((0, 0), vec![lane]);
    net
}

#[test]
fn the_heading_of_a_lane_in_the_network_is_found() {
    let net = network_with_one_lane();
    assert!(track_heading(&net, 0, 5.0).is_some());
}

#[test]
fn a_lane_missing_from_the_network_is_refused_without_a_panic() {
    let net = network_with_one_lane();
    assert_eq!(track_heading(&net, 99, 5.0), None);
    assert_eq!(track_heading(&PedestrianNet::default(), 0, 0.0), None);
}

/// A straight 100 m lane along x, long enough for the train's span to advance on it.
fn network_100_m() -> RailNetwork {
    let lane = FootLane::new(
        vec![Vec3::ZERO, Vec3::new(100.0, 0.0, 0.0)],
        Travel::Both,
        2.0,
    )
    .expect("a two-point lane");
    let mut net = PedestrianNet::default();
    net.insert_tile((0, 0), vec![lane]);
    RailNetwork(net)
}

fn chassis_at(x: f32, y: f32, heading_rad: f32) -> ChassisState {
    let mut ch = ChassisState::new(10_000.0, Vec2::new(x, y), heading_rad);
    ch.elevation_z = 0.0;
    ch
}

#[test]
fn a_vehicle_waits_while_the_network_is_still_streaming_in() {
    let mut rail = RailPlayer::new(10_000.0, 10.0);
    let mut ch = chassis_at(5.0, 0.0, 0.0);
    let empty = RailNetwork(PedestrianNet::default());
    assert!(!place_on_track(&mut rail, &mut ch, &empty));
    assert!(rail.train.is_none());
    assert!(
        !rail.gave_up,
        "no track yet is not a failure: it keeps waiting"
    );
}

#[test]
fn a_vehicle_on_the_track_facing_along_it_is_placed_forward() {
    let net = network_100_m();
    let along = track_heading(&net.0, 0, 50.0).expect("lane 0 exists");
    let mut rail = RailPlayer::new(10_000.0, 10.0);
    let mut ch = chassis_at(50.0, 0.5, along);
    assert!(place_on_track(&mut rail, &mut ch, &net));
    let train = rail.train.as_ref().expect("the vehicle is on a train now");
    assert_eq!(train.lane, 0);
    assert_eq!(train.dir, 1, "facing along the lane: towards its end");
    assert!(!rail.gave_up);
}

#[test]
fn a_vehicle_facing_against_the_track_is_placed_backward() {
    let net = network_100_m();
    let along = track_heading(&net.0, 0, 50.0).expect("lane 0 exists");
    let mut rail = RailPlayer::new(10_000.0, 10.0);
    let mut ch = chassis_at(50.0, 0.5, along + std::f32::consts::PI);
    assert!(place_on_track(&mut rail, &mut ch, &net));
    let train = rail.train.as_ref().expect("the vehicle is on a train now");
    assert_eq!(train.dir, -1, "facing against the lane: towards its start");
}

#[test]
fn a_vehicle_far_from_any_track_stays_a_road_vehicle() {
    let net = network_100_m();
    let mut rail = RailPlayer::new(10_000.0, 10.0);
    let mut ch = chassis_at(50.0, 300.0, 0.0);
    assert!(!place_on_track(&mut rail, &mut ch, &net));
    assert!(rail.train.is_none());
    assert!(
        rail.gave_up,
        "a vehicle with no track in reach gives up for good"
    );
}
