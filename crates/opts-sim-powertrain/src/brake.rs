//! Brake blending as numbers: how a brake demand is split between the motor and the service brake.
//!
//! All torques are sizes at the motor shaft (Nm); the host converts the friction part to the wheels. The motor
//! brakes first and the service brake fills the rest of the pedal demand, so the same pedal gives the same
//! deceleration whatever the battery can take. Releasing the accelerator brakes lightly with the motor alone
//! (owner answer 5 of decision 0102); nothing replaces that part when the battery is full.

use serde::{Deserialize, Serialize};

use crate::error::{positive, within, SpecError};

/// Data of the brake blending.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BrakeSpec {
    /// Brake torque with the accelerator released, as a share of the peak motor torque, 0 to 1.
    pub release_share: f64,
    /// Brake torque of the full pedal at the motor shaft (Nm), motor and service brake together.
    pub full_pedal_torque: f64,
    /// Motor speed below which the brake torque of the motor fades to zero (rad/s).
    pub fade_speed: f64,
}

/// A brake demand split between the motor and the service brake.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BrakeSplit {
    /// Part of the motor (Nm).
    pub motor_torque: f64,
    /// Part of the service brake (Nm at the motor shaft).
    pub friction_torque: f64,
    /// The motor part as the size of [`crate::DriveInputs::demand`], 0 to 1.
    pub motor_demand: f64,
}

impl BrakeSpec {
    pub(crate) fn validate(&self) -> Result<(), SpecError> {
        within("brake.release_share", self.release_share, 0.0, 1.0)?;
        positive("brake.full_pedal_torque", self.full_pedal_torque)?;
        positive("brake.fade_speed", self.fade_speed)
    }

    /// Splits the demand of the pedals (each 0 to 1). `peak_torque` is the peak motor torque and `available` the
    /// regeneration torque that the last step reported ([`crate::DriveOutputs::regeneration_available`]).
    #[must_use]
    pub fn split(
        &self,
        accelerator: f64,
        pedal: f64,
        peak_torque: f64,
        available: f64,
    ) -> BrakeSplit {
        let pedal_torque = pedal.clamp(0.0, 1.0) * self.full_pedal_torque;
        let released = if accelerator <= 0.0 {
            self.release_share * peak_torque
        } else {
            0.0
        };
        let motor_torque = pedal_torque
            .max(released)
            .min(available)
            .min(peak_torque)
            .max(0.0);
        BrakeSplit {
            motor_torque,
            friction_torque: (pedal_torque - motor_torque).max(0.0),
            motor_demand: motor_torque / peak_torque,
        }
    }
}

#[cfg(test)]
#[path = "brake/tests/unit.rs"]
mod tests;
