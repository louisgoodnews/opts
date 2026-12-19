//! Track placement of the player's tram and its route choice at the points.

use opts_bevy::bevy::prelude::*;
use opts_sim::pedestrian::{LaneId, PedestrianNet};
use opts_sim::rail::{Branch, Train};

use super::player::RailPlayer;
use super::{RailNetwork, SWITCH_REACH_M};

/// The track heading at arc length `s` of `lane`; `None` when the lane is not in the network.
fn track_heading(net: &PedestrianNet, lane: LaneId, s: f32) -> Option<f32> {
    net.lane(lane).map(|l| l.at(s).1)
}

/// Puts a rail vehicle that has no train yet on the nearest track; gives up (it stays a road
/// vehicle) when none is near. Returns false when the vehicle is not on a track this frame.
pub(super) fn place_on_track(
    rail: &mut RailPlayer,
    ch: &mut opts_sim::vehicle::chassis::ChassisState,
    net: &RailNetwork,
) -> bool {
    if net.0.lane_count() == 0 {
        return false; // tiles still streaming in
    }
    let p = Vec3::new(ch.position.x, ch.position.y, ch.elevation_z);
    match net.0.nearest(p, rail.snap_m) {
        Some((lane, s, dist)) => {
            let Some(h) = track_heading(&net.0, lane, s) else {
                tracing::error!(
                    lane,
                    "rail vehicle: the nearest track lane is not in the network; it stays a road vehicle"
                );
                rail.gave_up = true;
                return false;
            };
            let along = (h - ch.heading_rad).cos();
            let dir = if along >= 0.0 { 1 } else { -1 };
            tracing::info!(lane, s, dist, dir, "rail vehicle placed on the track");
            let mut train = Train::new(lane, s, dir);
            // The chassis position is the body's origin; the train point (front bogie)
            // lies one half span ahead of it.
            train.advance(rail.span, &net.0);
            rail.train = Some(train);
        }
        None => {
            let nearest = net.0.nearest(p, 5_000.0).map(|(_, _, d)| d);
            tracing::error!(
                at = %opts_bevy::position_tag(),
                nearest_track_m = ?nearest,
                "rail vehicle spawned more than {} m from any track; it stays a road vehicle",
                rail.snap_m
            );
            rail.gave_up = true;
            return false;
        }
    }
    true
}

/// Route choice at the next point (the `rail_branch_*` actions: the arrows) and the toggle of the
/// points ahead.
pub(super) fn choose_branch(
    train: &mut Train,
    (keyboard, action_keys): (
        &ButtonInput<KeyCode>,
        &Option<Res<opts_bevy::action_keys::ActionKeys>>,
    ),
    typing: bool,
    net: &RailNetwork,
) {
    let keys = opts_bevy::action_keys::resolve(action_keys);
    if typing {
    } else if keys.just_pressed(keyboard, "rail_branch_left") {
        train.branch = Branch::Left;
    } else if keys.just_pressed(keyboard, "rail_branch_straight") {
        train.branch = Branch::Straight;
    } else if keys.just_pressed(keyboard, "rail_branch_right") {
        train.branch = Branch::Right;
    } else if keys.just_pressed(keyboard, "rail_switch_toggle") {
        // The points ahead: the next way they offer, in the order straight, left, right.
        if let Some(ahead) = train.next_switch(&net.0, SWITCH_REACH_M) {
            let at = ahead
                .branches
                .iter()
                .position(|b| *b == train.branch)
                .unwrap_or(0);
            train.branch = ahead.branches[(at + 1) % ahead.branches.len()];
        }
    }
}

#[cfg(test)]
mod tests {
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
}
