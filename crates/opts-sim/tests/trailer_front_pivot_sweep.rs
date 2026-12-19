//! The trailer-front joint pivots about the hitch for many trailers and many angles.
//!
//! Each case is one trailer geometry (its hitch on the leader, its front coupling and axle
//! distance, its joint limit) swept over the articulation yaw `α` and over the render's pitch
//! `β` and roll `γ`. The joint `J = joint_transform(H, α, β, γ)` must fix the hitch `H`, and it
//! must carry the trailer's rest origin to the origin the simulation places at `α`, so the
//! trailer's front coupling stays on `H` for every case.

use glam::{DVec2, DVec3, DVec4};
use opts_sim::vehicle::trailer::TrailerKinematics;
use opts_sim::vehicle::trailer_front::joint_transform;

/// One trailer: the leader's rear coupling, the trailer's front coupling (own frame), the
/// trailer's rear axle distance and its joint limit (degrees).
struct Trailer {
    name: &'static str,
    hitch: DVec2,
    front: DVec2,
    axle: f64,
    max_alpha_deg: f64,
}

const TRAILERS: [Trailer; 4] = [
    Trailer {
        name: "citybus trailer",
        hitch: DVec2::new(0.0, -4.421),
        front: DVec2::new(0.0, 4.116),
        axle: 5.0,
        max_alpha_deg: 52.5,
    },
    Trailer {
        name: "fixture trailer",
        hitch: DVec2::new(0.0, -5.0),
        front: DVec2::new(0.0, 1.0),
        axle: 7.0,
        max_alpha_deg: 52.5,
    },
    Trailer {
        name: "offset coupling",
        hitch: DVec2::new(0.3, -3.6),
        front: DVec2::new(-0.2, 3.0),
        axle: 4.2,
        max_alpha_deg: 45.0,
    },
    Trailer {
        name: "long lorry trailer",
        hitch: DVec2::new(-0.1, -6.8),
        front: DVec2::new(0.4, 2.2),
        axle: 9.5,
        max_alpha_deg: 60.0,
    },
];

/// The yaw grid, in degrees: every trailer's limit is at least 40°.
fn yaw_grid() -> impl Iterator<Item = f64> {
    (-8..=8).map(|k| f64::from(k) * 5.0)
}

/// The trailer's front coupling offset from its origin, in the leader's frame at heading `h`:
/// the same forward `(sin h, cos h)` and right `(cos h, -sin h)` the simulation uses.
fn front_offset(front: DVec2, h: f64) -> DVec2 {
    DVec2::new(h.cos(), -h.sin()) * front.x + DVec2::new(h.sin(), h.cos()) * front.y
}

/// The origin the simulation places at yaw `alpha` (radians), with the leader at rest.
fn sim_origin(t: &Trailer, alpha: f64) -> DVec2 {
    let mut seg =
        TrailerKinematics::new(t.hitch, t.front, t.axle, t.max_alpha_deg, DVec2::ZERO, 0.0);
    seg.heading = alpha;
    seg.step(DVec2::ZERO, 0.0, 0.0).origin
}

fn hitch3(t: &Trailer) -> DVec3 {
    DVec3::new(t.hitch.x, t.hitch.y, 0.4)
}

fn apply(j: glam::DMat4, p: DVec3) -> DVec3 {
    (j * DVec4::from((p, 1.0))).truncate()
}

#[test]
fn the_front_coupling_sits_on_the_hitch_for_every_trailer_and_angle() {
    for t in &TRAILERS {
        for deg in yaw_grid() {
            let alpha = deg.to_radians();
            let origin = sim_origin(t, alpha);
            // The simulation's own placement: the front coupling is the hitch.
            let front_world = origin + front_offset(t.front, alpha);
            assert!(
                front_world.distance(t.hitch) < 1e-9,
                "{} at {deg} deg: front coupling {front_world:?} off the hitch {:?}",
                t.name,
                t.hitch
            );
        }
    }
}

#[test]
fn the_joint_fixes_the_hitch_for_every_trailer_angle_pitch_and_roll() {
    let mut cases = 0;
    for t in &TRAILERS {
        let h = hitch3(t);
        for deg in yaw_grid() {
            for beta_deg in [-3.0, 0.0, 3.0] {
                for gamma_deg in [-2.0, 0.0, 2.0] {
                    let j = joint_transform(
                        h,
                        deg.to_radians(),
                        f64::to_radians(beta_deg),
                        f64::to_radians(gamma_deg),
                    );
                    let fixed = apply(j, h);
                    assert!(
                        fixed.distance(h) < 1e-9,
                        "{} at yaw {deg}, pitch {beta_deg}, roll {gamma_deg}: hitch moved to {fixed:?}",
                        t.name
                    );
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(cases, TRAILERS.len() * 17 * 9);
}

#[test]
fn the_joint_carries_the_rest_origin_to_the_simulated_origin() {
    for t in &TRAILERS {
        let h = hitch3(t);
        // At rest the trailer hangs straight behind the hitch: its origin is `H - front`.
        let back = front_offset(t.front, 0.0);
        let rest = DVec3::new(t.hitch.x - back.x, t.hitch.y - back.y, h.z);
        for deg in yaw_grid() {
            let alpha = deg.to_radians();
            let j = joint_transform(h, alpha, 0.0, 0.0);
            let got = apply(j, rest);
            let origin = sim_origin(t, alpha);
            let want = DVec3::new(origin.x, origin.y, h.z);
            assert!(
                got.distance(want) < 1e-6,
                "{} at yaw {deg}: joint gives {got:?}, the simulation {want:?}",
                t.name
            );
        }
    }
}
