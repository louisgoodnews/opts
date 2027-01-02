//! Motor and inverter at one speed and one battery voltage: torque limit and power over the torque.
//!
//! Torques are sizes here; `opposing` says that the torque acts against the motion. Forward and reverse are
//! therefore the same calculation.

use crate::{DriveSpec, InverterSpec};

/// Where the power of the drive goes (W).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct DrivePower {
    pub mechanical: f64,
    pub copper: f64,
    pub iron: f64,
    pub inverter: f64,
}

impl DrivePower {
    /// Power the drive takes from the DC link; negative while it returns energy.
    pub fn total(self) -> f64 {
        self.mechanical + self.copper + self.iron + self.inverter
    }
}

/// One operating point.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Operating<'a> {
    spec: &'a DriveSpec,
    speed: f64,
    flux_limit: f64,
    max_torque: Option<f64>,
}

impl<'a> Operating<'a> {
    pub fn new(spec: &'a DriveSpec, speed: f64, dc_voltage: f64) -> Self {
        let speed = speed.abs();
        let electrical = speed * f64::from(spec.motor.pole_pairs);
        let flux_limit = InverterSpec::flux_limit(dc_voltage, electrical);
        let max_torque = spec
            .motor
            .max_torque_current(spec.inverter.max_current, flux_limit)
            .map(|iq| iq * spec.motor.torque_constant());
        Self {
            spec,
            speed,
            flux_limit,
            max_torque,
        }
    }

    /// Whether the inverter can control the motor at this speed.
    pub fn controllable(&self) -> bool {
        self.max_torque.is_some()
    }

    /// Torque limit from current and voltage (Nm); 0 when the motor cannot be controlled.
    pub fn max_torque(&self) -> f64 {
        self.max_torque.unwrap_or(0.0)
    }

    /// Brake torque limit (Nm): the torque limit, faded to zero near standstill.
    pub fn max_braking(&self) -> f64 {
        self.max_torque() * (self.speed / self.spec.brake.fade_speed).min(1.0)
    }

    /// The power at `torque`, which must not exceed [`Self::max_torque`].
    pub fn power(&self, torque: f64, opposing: bool) -> DrivePower {
        let currents = self.spec.motor.currents(torque, self.flux_limit);
        let sign = if opposing { -1.0 } else { 1.0 };
        DrivePower {
            mechanical: sign * torque * self.speed,
            copper: self.spec.motor.copper_loss(currents),
            iron: self.spec.motor.iron_loss_at(self.speed),
            inverter: self.spec.inverter.loss(currents.magnitude()),
        }
    }

    /// The blocked inverter: the shaft carries the iron and friction loss. Returns the drag torque and the power.
    pub fn blocked(&self) -> (f64, DrivePower) {
        let iron = self.spec.motor.iron_loss_at(self.speed);
        let power = DrivePower {
            mechanical: -iron,
            iron,
            ..DrivePower::default()
        };
        (self.spec.motor.iron_loss * self.speed, power)
    }
}
