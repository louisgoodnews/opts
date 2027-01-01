//! Unit tests of `opts-world-load/src/rail/switch.rs`.

use super::*;
use opts_sim::pedestrian::{FootLane, Travel};

fn net() -> PedestrianNet {
    let lane = |a: Vec3, b: Vec3| FootLane::new(vec![a, b], Travel::Both, 1.0).unwrap();
    let mut n = PedestrianNet::default();
    n.insert_tile(
        (0, 0),
        vec![
            lane(Vec3::ZERO, Vec3::new(0.0, 100.0, 0.0)),
            lane(Vec3::new(0.0, 100.0, 0.0), Vec3::new(0.0, 200.0, 0.0)),
            lane(Vec3::new(0.0, 100.0, 0.0), Vec3::new(50.0, 150.0, 0.0)),
        ],
    );
    n
}

#[test]
fn the_points_ahead_name_their_ways_and_the_one_chosen() {
    let n = net();
    let mut t = Train::new(0, 70.0, 1);
    let p = points_ahead(&t, &n, 120.0).expect("points ahead");
    assert!((p.distance_m - 30.0).abs() < 1e-3);
    assert_eq!(p.chosen, Branch::Straight);
    t.branch = Branch::Right;
    assert_eq!(points_ahead(&t, &n, 120.0).unwrap().chosen, Branch::Right);
    // A way the points do not offer is not chosen.
    t.branch = Branch::Left;
    assert_eq!(
        points_ahead(&t, &n, 120.0).unwrap().chosen,
        Branch::Straight
    );
    assert!(points_ahead(&Train::new(1, 10.0, 1), &n, 500.0).is_none());
}
