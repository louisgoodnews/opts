//! Height, pitch and roll of the units of a consist on the ground, computed in the fixed step
//! (design D3, `docs/src/architecture/articulation-physics.md`).
//!
//! `opts-sim` has no ground: the host samples four heights per unit (rear axle and front joint,
//! each at both sides) at the points [`GroundProbe::points`] names and hands them to
//! [`VehicleSimulation::apply_ground`](super::VehicleSimulation::apply_ground). Everything
//! else — the goal pose, the first-order filter with the fixed time step, the joint variables
//! `β` and `γ` — is computed here, so it is a function of the fixed step alone.
//!
//! Conventions: pitch is nose up positive, roll right side up positive, `β = leader pitch -
//! pitch` and `γ = roll - leader roll` (`docs/src/architecture/bellows-census.md`).

use glam::Vec2;
use serde::{Deserialize, Serialize};

/// Largest pitch and roll of a body (rad).
pub const MAX_TILT_RAD: f32 = 0.35;
/// Response rate of the height onto the ground (1/s).
pub const RISE_RATE: f32 = 25.0;
/// Response rate of pitch and roll (1/s).
pub const TILT_RATE: f32 = 10.0;

/// Where a unit stands and which ground points describe it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundProbe {
    /// World position of the unit's origin (simulation space).
    pub origin: Vec2,
    /// Heading of the unit (compass radians).
    pub heading: f32,
    /// Position `y` of the rear axle in the unit's frame.
    pub rear_y: f32,
    /// Position `y` of the front axle (head) or front joint (following unit).
    pub front_y: f32,
    /// Track width the sides are sampled at (m).
    pub track_m: f32,
}

impl GroundProbe {
    /// The four world points to sample, in the order of [`GroundSample::from_heights`]:
    /// rear left, rear right, front left, front right (left is `-x` of the unit's frame).
    #[must_use]
    pub fn points(&self) -> [Vec2; 4] {
        let (sin, cos) = self.heading.sin_cos();
        let at = |ly: f32, side: f32| {
            let lat = side * self.track_m * 0.5;
            Vec2::new(
                self.origin.x + sin * ly + cos * lat,
                self.origin.y + cos * ly - sin * lat,
            )
        };
        [
            at(self.rear_y, -1.0),
            at(self.rear_y, 1.0),
            at(self.front_y, -1.0),
            at(self.front_y, 1.0),
        ]
    }

    fn length(&self) -> f32 {
        (self.front_y - self.rear_y).max(1.0)
    }
}

/// Ground heights (m) at the four points of a [`GroundProbe`], with its geometry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundSample {
    /// Rear left, rear right, front left, front right.
    pub heights: [f32; 4],
    /// The probe the heights were taken at.
    pub probe: GroundProbe,
}

impl GroundSample {
    /// Pairs the heights (in the order of [`GroundProbe::points`]) with their probe.
    #[must_use]
    pub fn from_heights(probe: GroundProbe, heights: [f32; 4]) -> Self {
        Self { heights, probe }
    }

    /// The pose the unit settles to on this ground: height at its origin, pitch and roll.
    #[must_use]
    pub fn goal(&self) -> UnitBody {
        let [rl, rr, fl, fr] = self.heights;
        let length = self.probe.length();
        let (g_rear, g_front) = ((rl + rr) * 0.5, (fl + fr) * 0.5);
        // The origin lies between the rear axle and the front joint (or beyond them).
        let t = ((0.0 - self.probe.rear_y) / length).clamp(-1.0, 2.0);
        UnitBody {
            elevation: g_rear + (g_front - g_rear) * t,
            pitch: ((g_front - g_rear) / length)
                .atan()
                .clamp(-MAX_TILT_RAD, MAX_TILT_RAD),
            roll: (((fr + rr) - (fl + rl)) * 0.5 / self.probe.track_m.max(0.5))
                .atan()
                .clamp(-MAX_TILT_RAD, MAX_TILT_RAD),
        }
    }
}

/// Height, pitch and roll of a unit (filtered state).
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct UnitBody {
    /// Height of the unit's origin above the datum (m).
    pub elevation: f32,
    /// Pitch, nose up positive (rad).
    pub pitch: f32,
    /// Roll, right side up positive (rad).
    pub roll: f32,
}

impl UnitBody {
    /// Moves the state towards `goal` by one step of `dt` seconds (first-order filters, rates
    /// [`RISE_RATE`] and [`TILT_RATE`]).
    pub fn settle(&mut self, goal: UnitBody, dt: f32) {
        let rise = 1.0 - (-RISE_RATE * dt).exp();
        let tilt = 1.0 - (-TILT_RATE * dt).exp();
        self.elevation += (goal.elevation - self.elevation) * rise;
        self.pitch += (goal.pitch - self.pitch) * tilt;
        self.roll += (goal.roll - self.roll) * tilt;
    }
}

/// `β` in degrees for a unit pitched `pitch` behind one pitched `leader_pitch` (nose up
/// positive): the end of the bellows joined to a nose-up follower turns the other way.
#[must_use]
pub fn joint_beta_deg(leader_pitch: f32, pitch: f32) -> f32 {
    (leader_pitch - pitch).to_degrees()
}

#[cfg(test)]
#[path = "ground/tests/unit.rs"]
mod tests;
