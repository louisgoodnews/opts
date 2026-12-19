//! The trailer-front seam holds over a grid of angles and over several trailer geometries.
//!
//! `trailer_seam_pitch_roll.rs` checks five hand-picked angles for one trailer. This sweep takes
//! a grid of yaw, pitch and roll (`alpha`, `beta`, `gamma`) for four trailers whose hitch and front
//! coupling sit at different places on the leader and on the trailer. For each case it checks the
//! three facts of the seam: the trailer's front coupling stays on the hitch `H`, the joint fixes
//! `H` (the pivot sits at the hitch), and the joint carries the trailer's rest points to the same
//! place as the body placement does.

use bevy::math::{DVec3, Quat, Vec3};
use opts_bevy::articulation::{joint_model_transform, segment_placement};
use opts_bevy::{bevy_to_omsi_pos, omsi_to_bevy_pos};
use opts_sim::vehicle::trailer_front::joint_transform;

/// One trailer: its hitch on the leader and its front coupling on the trailer (both OMSI).
struct Trailer {
    name: &'static str,
    hitch: DVec3,
    front: Vec3,
}

/// Four geometries: the live test's trailer and three with the hitch and coupling moved.
const TRAILERS: [Trailer; 4] = [
    Trailer {
        name: "base",
        hitch: DVec3::new(0.0, -4.4, 0.4),
        front: Vec3::new(0.0, 1.0, 0.4),
    },
    Trailer {
        name: "offset-hitch",
        hitch: DVec3::new(0.3, -3.9, 0.5),
        front: Vec3::new(0.2, 1.4, 0.5),
    },
    Trailer {
        name: "short-drawbar",
        hitch: DVec3::new(-0.2, -9.1, 0.45),
        front: Vec3::new(0.0, 0.6, 0.38),
    },
    Trailer {
        name: "long-drawbar",
        hitch: DVec3::new(0.0, -14.0, 0.4),
        front: Vec3::new(-0.1, 1.2, 0.6),
    },
];

/// Points of the trailer's front face in its model frame (OMSI).
const FACE: [Vec3; 4] = [
    Vec3::new(-1.2, 0.0, 0.0),
    Vec3::new(1.2, 0.2, 1.5),
    Vec3::new(-0.6, 0.0, 1.8),
    Vec3::new(0.6, 0.2, 0.0),
];

/// Grid of angles in degrees: yaw clockwise, pitch nose-up, roll right-side-up.
const YAWS: [f32; 13] = [
    -45.0, -37.5, -30.0, -22.5, -15.0, -7.5, 0.0, 7.5, 15.0, 22.5, 30.0, 37.5, 45.0,
];
const PITCHES: [f32; 5] = [-6.0, -3.0, 0.0, 3.0, 6.0];
const ROLLS: [f32; 5] = [-4.0, -2.0, 0.0, 2.0, 4.0];

/// Tolerance of the seam, metres (float error of the chain of transforms is about 1e-6).
const TOLERANCE_M: f32 = 1e-4;

/// The OMSI origin whose level placement pins the front coupling on the hitch for a Bevy yaw.
fn origin_for(t: &Trailer, yaw: f32) -> Vec3 {
    let hitch = omsi_to_bevy_pos(t.hitch.as_vec3());
    let level = Quat::from_rotation_y(yaw);
    bevy_to_omsi_pos(hitch - level * omsi_to_bevy_pos(t.front))
}

/// A model point of the trailer, in Bevy space, under the body placement for `(alpha, beta, gamma)`
/// in radians.
fn body_point(t: &Trailer, m: Vec3, alpha: f32, beta: f32, gamma: f32) -> Vec3 {
    let (pos, r) = segment_placement(origin_for(t, -alpha), t.front, -alpha, -beta, gamma);
    pos + r * omsi_to_bevy_pos(m)
}

/// The same model point carried by the trailer-front joint, in Bevy space.
fn joint_point(t: &Trailer, rest: Vec3, alpha: f32, beta: f32, gamma: f32) -> Vec3 {
    let j = joint_transform(t.hitch, f64::from(alpha), f64::from(beta), f64::from(gamma));
    joint_model_transform(j).transform_point(rest)
}

/// Every `(alpha, beta, gamma)` of the grid, in radians.
fn grid() -> impl Iterator<Item = (f32, f32, f32)> {
    YAWS.iter().flat_map(|&a| {
        PITCHES.iter().flat_map(move |&b| {
            ROLLS
                .iter()
                .map(move |&g| (a.to_radians(), b.to_radians(), g.to_radians()))
        })
    })
}

#[test]
fn the_front_coupling_stays_on_the_hitch_over_the_grid() {
    let mut cases = 0;
    for t in &TRAILERS {
        let hitch = omsi_to_bevy_pos(t.hitch.as_vec3());
        for (a, b, g) in grid() {
            let front = body_point(t, t.front, a, b, g);
            assert!(
                front.distance(hitch) < TOLERANCE_M,
                "{}: alpha {a} beta {b} gamma {g}: front {front:?} vs hitch {hitch:?}",
                t.name
            );
            cases += 1;
        }
    }
    println!("front on hitch: {cases} cases");
}

#[test]
fn the_joint_pivots_about_the_hitch_over_the_grid() {
    let mut cases = 0;
    for t in &TRAILERS {
        let hitch = omsi_to_bevy_pos(t.hitch.as_vec3());
        for (a, b, g) in grid() {
            let pivot = joint_point(t, hitch, a, b, g).distance(hitch);
            assert!(
                pivot < TOLERANCE_M,
                "{}: alpha {a} beta {b} gamma {g}: the joint moves the hitch by {pivot} m",
                t.name
            );
            cases += 1;
        }
    }
    println!("joint pivot at hitch: {cases} cases");
}

#[test]
fn the_body_and_the_joint_agree_over_the_grid() {
    let mut cases = 0;
    for t in &TRAILERS {
        for (a, b, g) in grid() {
            for m in FACE {
                let rest = body_point(t, m, 0.0, 0.0, 0.0);
                let body = body_point(t, m, a, b, g);
                let joint = joint_point(t, rest, a, b, g);
                assert!(
                    joint.distance(body) < TOLERANCE_M,
                    "{}: alpha {a} beta {b} gamma {g} point {m:?}: joint {joint:?} body {body:?}",
                    t.name
                );
                cases += 1;
            }
        }
    }
    println!("body and joint agree: {cases} cases");
}
