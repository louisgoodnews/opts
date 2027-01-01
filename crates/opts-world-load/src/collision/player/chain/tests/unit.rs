//! Unit tests of `opts-world-load/src/collision/player/chain.rs`.

use super::*;
use opts_sim::{TrailerKinematics, VehicleSimulation};

fn bus_with_trailer(max_alpha_deg: f64) -> VehicleSimulation {
    let mut sim = VehicleSimulation::new_standard_bus(12_000.0, 5.9);
    let trailer = TrailerKinematics::new(
        DVec2::new(0.0, -3.0),
        DVec2::new(0.0, 2.0),
        5.0,
        max_alpha_deg,
        DVec2::ZERO,
        0.0,
    );
    sim.consist.push(trailer);
    sim
}

#[test]
fn small_trailer_push_is_mostly_absorbed_by_joint_rotation() {
    let mut sim = bus_with_trailer(45.0);
    let head_before = sim.chassis.position;
    push_part(&mut sim, 1, DVec2::new(0.5, 0.0));
    assert!(sim.consist[0].heading.abs() > 0.2);
    let head_delta = sim.chassis.position.distance(head_before);
    // Only the small radial arc-chord excess (~0.06 m) reaches the head.
    assert!(
        head_delta > 0.0 && head_delta < 0.1,
        "expected small radial remainder, got {head_delta:.4} m"
    );
}

#[test]
fn large_trailer_push_clamps_joint_and_spreads_remainder_to_head() {
    let mut sim = bus_with_trailer(15.0);
    let head_before = sim.chassis.position;
    push_part(&mut sim, 1, DVec2::new(3.0, 0.0));
    let alpha = wrap_pi(sim.consist[0].heading - f64::from(sim.chassis.heading_rad));
    assert!((alpha.abs() - sim.consist[0].max_alpha).abs() < 1e-4);
    assert!(
        sim.chassis.position.distance(head_before) > 0.5,
        "excess push must spread forward into the head"
    );
}
