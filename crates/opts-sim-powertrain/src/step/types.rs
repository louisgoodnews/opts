//! State, inputs and outputs of the step.

use serde::{Deserialize, Serialize};

use crate::{ActiveLimit, CheckedSpec, ConsumptionMode};

/// Largest motor speed the step calculates with (rad/s), far above every real motor.
const MAX_SPEED: f64 = 1.0e5;
/// Largest auxiliary load and generator power the step calculates with (W).
const MAX_POWER: f64 = 1.0e9;

/// What the drive keeps from step to step. Slice 1b adds temperatures.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DriveState {
    /// State of charge, 0 to 1.
    pub charge: f64,
    /// Voltage of the slow voltage drop (V), positive after discharging.
    pub polarisation: f64,
    /// Terminal voltage of the last step (V).
    pub terminal_voltage: f64,
    /// Motor torque of the last step (Nm).
    pub torque: f64,
}

impl DriveState {
    /// A drive at rest with `charge`, clamped to the charge window of the battery.
    #[must_use]
    pub fn new(spec: &CheckedSpec, charge: f64) -> Self {
        let battery = &spec.get().battery;
        let charge = finite(charge).clamp(battery.min_charge, battery.max_charge);
        Self {
            charge,
            polarisation: 0.0,
            terminal_voltage: battery.open_circuit_voltage(charge),
            torque: 0.0,
        }
    }
}

/// What the host gives the drive for one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DriveInputs {
    /// Torque demand as a share of the peak torque, -1 to 1, positive forwards. Only its size counts while braking.
    pub demand: f64,
    /// The demand is a brake demand: the torque acts against the motion and fades out at standstill.
    pub braking: bool,
    /// Motor speed (rad/s), positive forwards.
    pub motor_speed: f64,
    /// Share of the drive torque that ASR allows, 0 to 1.
    pub traction_share: f64,
    /// False while ABS forbids braking with the motor.
    pub regeneration_allowed: bool,
    /// Load of the auxiliaries (W).
    pub auxiliary_load: f64,
    /// Power offered by a generator (W); 0 until slice 5.
    pub generator_power: f64,
    /// How the current changes the charge.
    pub mode: ConsumptionMode,
}

impl Default for DriveInputs {
    fn default() -> Self {
        Self {
            demand: 0.0,
            braking: false,
            motor_speed: 0.0,
            traction_share: 1.0,
            regeneration_allowed: true,
            auxiliary_load: 0.0,
            generator_power: 0.0,
            mode: ConsumptionMode::Realistic,
        }
    }
}

/// `value`, or 0 when it is not finite.
fn finite(value: f64) -> f64 {
    if value.is_finite() {
        value
    } else {
        0.0
    }
}

impl DriveInputs {
    /// The inputs inside their ranges.
    pub(super) fn sanitised(self) -> Self {
        Self {
            demand: finite(self.demand).clamp(-1.0, 1.0),
            motor_speed: finite(self.motor_speed).clamp(-MAX_SPEED, MAX_SPEED),
            traction_share: finite(self.traction_share).clamp(0.0, 1.0),
            auxiliary_load: finite(self.auxiliary_load).clamp(0.0, MAX_POWER),
            generator_power: finite(self.generator_power).clamp(0.0, MAX_POWER),
            ..self
        }
    }
}

/// What the drive did in one step. Powers and currents are positive when they leave the battery.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DriveOutputs {
    /// Torque at the motor shaft (Nm).
    pub motor_torque: f64,
    /// Torque at the wheels after the gear (Nm).
    pub wheel_torque: f64,
    /// Largest brake torque the motor could give in this step (Nm, as a size).
    pub regeneration_available: f64,
    /// Terminal power of the battery (W).
    pub battery_power: f64,
    /// Battery current (A).
    pub battery_current: f64,
    /// Terminal voltage of the battery (V).
    pub battery_voltage: f64,
    /// Open-circuit voltage this step used (V).
    pub open_circuit_voltage: f64,
    /// Polarisation voltage this step used (V).
    pub polarisation_voltage: f64,
    /// Power at the motor shaft (W), negative while braking.
    pub mechanical_power: f64,
    /// Power the motor and inverter return to the DC link (W), for the auxiliaries and the battery.
    pub recovered_power: f64,
    /// Copper loss of the motor (W).
    pub copper_loss: f64,
    /// Iron and friction loss of the motor (W).
    pub iron_loss: f64,
    /// Loss of the inverter (W).
    pub inverter_loss: f64,
    /// Loss of the gear (W), outside the DC link.
    pub gear_loss: f64,
    /// Loss in the series resistance of the battery (W).
    pub battery_loss: f64,
    /// Power the auxiliaries received (W), less than their load when the battery cannot supply it.
    pub auxiliary_power: f64,
    /// Generator power that was accepted (W).
    pub generator_power: f64,
    /// Power of a brake resistor (W); always 0 until slice 5.
    pub resistor_power: f64,
    /// What limited the torque.
    pub limit: ActiveLimit,
}
