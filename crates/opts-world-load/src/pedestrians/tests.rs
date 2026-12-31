//! Unit tests for `super` (`pedestrians.rs`).

use super::*;
use opts_traffic::{Aspect, SignalKey};

#[test]
fn passenger_curve_scales_walkers_and_wraps() {
    let curve = [(0.0, 0.2), (4.0, 0.0), (6.0, 1.0), (7.0, 1.2), (24.0, 0.2)];
    assert!((passenger_factor(&curve, 6.5) - 1.1).abs() < 1e-6);
    assert!((passenger_factor(&curve, 26.5) - passenger_factor(&curve, 2.5)).abs() < 1e-6);
    assert_eq!(passenger_factor(&[], 3.0), 1.0);
}

#[test]
fn holiday_calendar_scales_pedestrian_density_in_spawner() {
    let curve = [(0.0, 1.0), (24.0, 1.0)];
    let holidays = Holidays::parse(
        "[holiday]\n20261225\nChristmas\n\n[holidays]\n20260720\n20260724\nSummer\n",
    );
    // Weekday: 1.0; school holiday weekday: 0.85; Saturday: 0.8; public holiday / Sunday: 0.6.
    assert!((pedestrian_density_for_date(&curve, &holidays, 20261222, 12.0) - 1.0).abs() < 1e-6);
    assert!((pedestrian_density_for_date(&curve, &holidays, 20260721, 12.0) - 0.85).abs() < 1e-6);
    assert!((pedestrian_density_for_date(&curve, &holidays, 20261226, 12.0) - 0.8).abs() < 1e-6);
    assert!((pedestrian_density_for_date(&curve, &holidays, 20261225, 12.0) - 0.6).abs() < 1e-6);
}

/// A sidewalk running north to a crossing that runs east, governed by light `key`; the tile
/// is loaded into the network and the crossing into the gates, as the tile loader does.
#[test]
fn a_red_light_closes_the_crossing_of_a_resident_tile_until_the_tile_leaves() {
    use opts_sim::pedestrian::lane::Travel;
    let key: SignalKey = (7, 0);
    let sidewalk = FootLane::new(
        vec![Vec3::ZERO, Vec3::new(0.0, 10.0, 0.0)],
        Travel::Both,
        2.0,
    )
    .unwrap();
    let crossing = FootLane::new(
        vec![Vec3::new(0.0, 10.0, 0.0), Vec3::new(10.0, 10.0, 0.0)],
        Travel::Both,
        3.0,
    )
    .unwrap();
    let mut net = PedestrianNet::default();
    net.insert_tile((0, 0), vec![sidewalk, crossing.clone()]);
    let mut crossings = PedestrianCrossings::default();
    crossings.insert_tile((0, 0), vec![(key, crossing)]);
    let walker = Walker {
        lane: 0,
        s: 9.8,
        dir: 1,
        speed: 1.4,
        phase: 0.0,
        lateral: 0.5,
    };
    // Dark (no program) and green let the walker on; red holds it at the stop line.
    crossings.gates.set_aspect(key, Aspect::Off);
    assert!(!crossings.gates.holds(&net, &walker, 1.0));
    crossings.gates.set_aspect(key, Aspect::Stop);
    assert!(crossings.gates.holds(&net, &walker, 1.0));
    // An unloaded tile takes its crossings with it: the same light no longer holds anyone.
    crossings.remove_tile((0, 0));
    assert!(!crossings.gates.holds(&net, &walker, 1.0));
}
