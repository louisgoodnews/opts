//! One step of a fitted electric drive: the pedals become the demand of the motor and the part of
//! the service brake.

use opts_sim_powertrain::{step, ConsumptionMode, DriveInputs};

use super::ElectricDrive;
use crate::vehicle::fuel::{FuelMode, FuelState};

/// What the driver asks for and what the wheels do, for one step.
#[derive(Debug, Clone, Copy)]
pub(in crate::vehicle) struct DriverDemand {
    /// 1 forwards, -1 backwards, 0 with the selector in neutral.
    pub direction: f32,
    /// Accelerator, 0 to 1; exactly 0 when it is released.
    pub accelerator: f32,
    /// Brake pedal, 0 to 1; exactly 0 when it is released.
    pub pedal: f32,
    /// Mean rotation of the driven wheels (rad/s).
    pub wheel_speed_rad_s: f32,
    /// Share of the drive torque ASR lets through, 0 to 1.
    pub traction_share: f32,
    /// False while ABS acts.
    pub regeneration_allowed: bool,
}

/// Torques at the driven wheels for one step.
#[derive(Debug, Clone, Copy)]
pub(in crate::vehicle) struct WheelTorque {
    /// Torque of the motor (N·m, forward positive).
    pub motor_nm: f32,
    /// What the service brake has to add to the motor (N·m, never negative).
    pub friction_nm: f32,
}

/// The consumption mode of the drive for the player's choice.
fn consumption(mode: FuelMode) -> ConsumptionMode {
    match mode {
        FuelMode::Off => ConsumptionMode::Off,
        FuelMode::Realistic => ConsumptionMode::Realistic,
        FuelMode::Accelerated => ConsumptionMode::Accelerated,
    }
}

impl ElectricDrive {
    /// Advances the drive by `dt` seconds. `fuel` gives the consumption mode and a level that was
    /// set from outside, and shows the charge afterwards.
    pub(in crate::vehicle) fn step(
        &mut self,
        demand: &DriverDemand,
        fuel: Option<&mut FuelState>,
        dt: f32,
    ) -> WheelTorque {
        if let Some(fuel) = fuel.as_deref() {
            if self.shown != Some(fuel.content) {
                self.set_level(fuel.level());
            }
        }
        let mode = fuel.as_deref().map_or(FuelMode::default(), |f| f.mode);
        let gear = self.spec().gear;
        let in_gear = demand.direction != 0.0;
        let regeneration_allowed = demand.regeneration_allowed && in_gear;
        let available = match &self.outputs {
            Some(last) if regeneration_allowed => last.regeneration_available,
            _ => 0.0,
        };
        let accelerator = f64::from(demand.accelerator);
        let pedal = f64::from(demand.pedal);
        let split =
            self.spec()
                .brake
                .split(accelerator, pedal, self.spec().peak_torque(), available);
        let braking = pedal > 0.0 || (in_gear && accelerator <= 0.0);
        let inputs = DriveInputs {
            demand: if braking {
                split.motor_demand
            } else {
                f64::from(demand.direction) * accelerator
            },
            braking,
            motor_speed: f64::from(demand.wheel_speed_rad_s) * gear.ratio,
            traction_share: f64::from(demand.traction_share),
            regeneration_allowed,
            auxiliary_load: self.auxiliary_load_w,
            generator_power: 0.0,
            mode: consumption(mode),
        };
        let outputs = step(&self.spec, &mut self.state, &inputs, f64::from(dt));
        self.outputs = Some(outputs);
        if let Some(fuel) = fuel {
            self.show(fuel);
        }
        WheelTorque {
            motor_nm: outputs.wheel_torque as f32,
            // The same way through the gear as the brake torque of the motor, so the pedal gives
            // the same force whoever brakes.
            friction_nm: (split.friction_torque * gear.ratio / gear.efficiency) as f32,
        }
    }
}
