//! Data of a complete electric drive and its check.

use serde::{Deserialize, Serialize};

use crate::error::{positive, within, SpecError};
use crate::{BatterySpec, BrakeSpec, InverterSpec, MotorSpec};

/// Fixed gear between motor and wheels. There is no clutch: the wheels set the motor speed.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GearSpec {
    /// Motor turns for each wheel turn.
    pub ratio: f64,
    /// Efficiency, above 0 and up to 1, in both directions of the power.
    pub efficiency: f64,
}

/// Data of an electric drive, as a vehicle states it. [`DriveSpec::check`] turns it into the form the step takes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DriveSpec {
    /// Traction battery.
    pub battery: BatterySpec,
    /// Traction inverter.
    pub inverter: InverterSpec,
    /// Traction motor.
    pub motor: MotorSpec,
    /// Gear between motor and wheels.
    pub gear: GearSpec,
    /// Brake blending.
    pub brake: BrakeSpec,
}

/// A [`DriveSpec`] whose values have been checked. Reading one from a file checks it again.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "DriveSpec", into = "DriveSpec")]
pub struct CheckedSpec(DriveSpec);

impl DriveSpec {
    /// Checks every value.
    ///
    /// # Errors
    ///
    /// Returns the first value that is not finite, outside its range or out of order.
    pub fn check(self) -> Result<CheckedSpec, SpecError> {
        self.battery.validate()?;
        self.inverter.validate()?;
        self.motor.validate()?;
        positive("gear.ratio", self.gear.ratio)?;
        within(
            "gear.efficiency",
            self.gear.efficiency,
            f64::MIN_POSITIVE,
            1.0,
        )?;
        self.brake.validate()?;
        Ok(CheckedSpec(self))
    }

    /// Torque at the full inverter current (Nm), the torque that a demand of 1 asks for.
    #[must_use]
    pub fn peak_torque(&self) -> f64 {
        self.inverter.max_current * self.motor.torque_constant()
    }

    /// Inertia of the rotor seen from the wheels (kg m^2). The wheel step of the host has to add it.
    #[must_use]
    pub fn inertia_at_wheels(&self) -> f64 {
        self.motor.rotor_inertia * self.gear.ratio * self.gear.ratio
    }
}

impl TryFrom<DriveSpec> for CheckedSpec {
    type Error = SpecError;

    fn try_from(spec: DriveSpec) -> Result<Self, SpecError> {
        spec.check()
    }
}

impl From<CheckedSpec> for DriveSpec {
    fn from(spec: CheckedSpec) -> Self {
        spec.0
    }
}

impl CheckedSpec {
    /// The checked data.
    #[must_use]
    pub fn get(&self) -> &DriveSpec {
        &self.0
    }
}

#[cfg(test)]
#[path = "spec/tests/unit.rs"]
mod tests;
