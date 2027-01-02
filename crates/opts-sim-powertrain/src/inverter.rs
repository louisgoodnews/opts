//! Inverter: the current limit, the voltage limit of the battery side and the losses.
//!
//! The power limit is not a number of its own: it follows from the current limit and the battery voltage.

use serde::{Deserialize, Serialize};

use crate::error::{positive, within, SpecError};

/// Data of the traction inverter.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct InverterSpec {
    /// Highest motor current, peak value (A).
    pub max_current: f64,
    /// Loss while the inverter runs, independent of the current (W).
    pub fixed_loss: f64,
    /// Loss for each ampere of motor current (W/A).
    pub loss_per_ampere: f64,
}

impl InverterSpec {
    pub(crate) fn validate(&self) -> Result<(), SpecError> {
        positive("inverter.max_current", self.max_current)?;
        within("inverter.fixed_loss", self.fixed_loss, 0.0, f64::MAX)?;
        within(
            "inverter.loss_per_ampere",
            self.loss_per_ampere,
            0.0,
            f64::MAX,
        )
    }

    /// Highest flux linkage (Vs) the voltage can hold at the electrical speed `electrical_speed` (rad/s):
    /// `Udc / (sqrt(3) * we)`, infinite at standstill.
    #[must_use]
    pub fn flux_limit(dc_voltage: f64, electrical_speed: f64) -> f64 {
        if electrical_speed > 0.0 {
            dc_voltage / (3.0_f64.sqrt() * electrical_speed)
        } else {
            f64::INFINITY
        }
    }

    /// Loss at the motor current `current` (W).
    #[must_use]
    pub fn loss(&self, current: f64) -> f64 {
        self.fixed_loss + self.loss_per_ampere * current
    }
}
