//! Permanent-magnet synchronous motor, averaged over the switching period, with settled currents.

use serde::{Deserialize, Serialize};

use crate::error::{positive, within, SpecError};

/// Data of the traction motor.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MotorSpec {
    /// Pole pairs `p`.
    pub pole_pairs: u32,
    /// Flux linkage `psi` of the magnets (Vs).
    pub flux_linkage: f64,
    /// Inductance `L` (H).
    pub inductance: f64,
    /// Winding resistance `R` (ohm).
    pub resistance: f64,
    /// Iron and friction loss for each squared rad/s (W s^2).
    pub iron_loss: f64,
    /// Time constant `tau` of the torque (s).
    pub torque_time: f64,
    /// Inertia of the rotor (kg m^2).
    pub rotor_inertia: f64,
}

/// Motor currents in the rotor frame (A, peak values).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Currents {
    /// Field current `id`, zero or negative (field weakening).
    pub field: f64,
    /// Torque current `iq`, here always zero or positive.
    pub torque: f64,
}

impl Currents {
    /// Length of the current vector (A).
    #[must_use]
    pub fn magnitude(self) -> f64 {
        (self.field * self.field + self.torque * self.torque).sqrt()
    }
}

impl MotorSpec {
    pub(crate) fn validate(&self) -> Result<(), SpecError> {
        positive("motor.pole_pairs", f64::from(self.pole_pairs))?;
        positive("motor.flux_linkage", self.flux_linkage)?;
        positive("motor.inductance", self.inductance)?;
        positive("motor.resistance", self.resistance)?;
        within("motor.iron_loss", self.iron_loss, 0.0, f64::MAX)?;
        positive("motor.torque_time", self.torque_time)?;
        positive("motor.rotor_inertia", self.rotor_inertia)
    }

    /// Torque for each ampere of torque current (Nm/A): `1.5 * p * psi`.
    #[must_use]
    pub fn torque_constant(&self) -> f64 {
        1.5 * f64::from(self.pole_pairs) * self.flux_linkage
    }

    /// Largest torque current within the current limit and the flux limit (A), or `None` when no current inside
    /// the current limit can weaken the field enough, so the motor cannot be controlled.
    #[must_use]
    pub fn max_torque_current(&self, max_current: f64, flux_limit: f64) -> Option<f64> {
        let (l, psi) = (self.inductance, self.flux_linkage);
        let own = l * max_current;
        // Current limit alone: the whole current makes torque.
        if own * own + psi * psi <= flux_limit * flux_limit {
            return Some(max_current);
        }
        // Voltage limit alone: the field of the magnets is cancelled.
        let (field, torque) = (-psi / l, flux_limit / l);
        if field * field + torque * torque <= max_current * max_current {
            return Some(torque);
        }
        // Both limits: the intersection of the two circles.
        let field = (flux_limit * flux_limit - psi * psi - own * own) / (2.0 * l * psi);
        let rest = max_current * max_current - field * field;
        (rest >= 0.0).then(|| rest.sqrt())
    }

    /// The smallest currents that give `torque` (Nm, zero or positive) within the flux limit.
    #[must_use]
    pub fn currents(&self, torque: f64, flux_limit: f64) -> Currents {
        let (l, psi) = (self.inductance, self.flux_linkage);
        let iq = torque / self.torque_constant();
        let own = l * iq;
        let field = if own * own + psi * psi <= flux_limit * flux_limit {
            0.0
        } else {
            let room = (flux_limit * flux_limit - own * own).max(0.0);
            (room.sqrt() - psi) / l
        };
        Currents { field, torque: iq }
    }

    /// Copper loss `1.5 * R * (id^2 + iq^2)` (W).
    #[must_use]
    pub fn copper_loss(&self, currents: Currents) -> f64 {
        let (d, q) = (currents.field, currents.torque);
        1.5 * self.resistance * (d * d + q * q)
    }

    /// Iron and friction loss at `speed` (rad/s), in W.
    #[must_use]
    pub fn iron_loss_at(&self, speed: f64) -> f64 {
        self.iron_loss * speed * speed
    }
}

#[cfg(test)]
#[path = "motor/tests/unit.rs"]
mod tests;
