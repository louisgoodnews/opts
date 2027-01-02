//! The one source of wheel torque of a step: the scripts' drive, the electric drive or the
//! built-in drivetrain, in this order (decision 0102, slice 2).

use super::*;
use crate::vehicle::axle::AxleState;
use crate::vehicle::inputs::VehicleInputs;

/// Throttle below which the scripts' wheel torque is cut: the same idle threshold as the engine
/// model, so a bus at zero throttle creeps neither in drive nor in neutral (OPTS-151). The
/// electric drive uses it only to tell a released accelerator; its torque never passes the cut,
/// because that would remove the braking torque of the motor too.
pub(super) const THROTTLE_IDLE: f32 = 0.001;

/// What the drive and the brakes put on the wheels in one step.
#[derive(Debug, Clone, Copy)]
pub(super) struct WheelDemand {
    /// Torque at the driven wheels, summed over them (N·m, forward positive), after ASR.
    pub wheel_torque_nm: f32,
    /// Total brake force at the wheels (N, never negative), before ABS.
    pub brake_force_n: f32,
    /// Inertia geared to the driven wheels, summed over them (kg·m²).
    pub inertia_kg_m2: f32,
}

impl VehicleSimulation {
    /// Whether the electric drive moves the vehicle: it has one and no script drives.
    #[must_use]
    pub fn uses_electric_drive(&self) -> bool {
        self.electric.is_some() && self.script_drive.is_none()
    }

    /// The inputs the built-in drivetrain sees. With an electric drive its engine and retarder do
    /// not exist, and it only gives the resistances and the parking brake.
    pub(super) fn drivetrain_inputs(&self) -> VehicleInputs {
        let mut inputs = self.inputs;
        if self.uses_electric_drive() {
            inputs.set_throttle(0.0);
            inputs.set_retarder_stage(0);
        }
        inputs
    }

    /// Writes the drive and brake forces of this step's torque source into `forces`. Returns
    /// whether the wheel model ran.
    pub(super) fn apply_drive(
        &mut self,
        speed: f32,
        first_wheel_radius: f32,
        dt: f32,
        forces: &mut DrivetrainForces,
    ) -> bool {
        let was_spinning = std::mem::replace(&mut self.wheels_spinning, false);
        let moving = speed.abs() > STANDSTILL_M_S;
        if self.uses_electric_drive() {
            if moving && !was_spinning {
                self.roll_wheels(speed);
            }
            let demand = self.electric_demand(speed, first_wheel_radius, dt, forces);
            return self.compute_wheel_forces(demand, speed, first_wheel_radius, dt, forces);
        }
        let torque_cut = self.fuel_step(dt);
        forces.tractive_force_n *= torque_cut;
        let Some(d) = self.script_drive else {
            return false;
        };
        if moving && !was_spinning {
            self.roll_wheels(speed);
        }
        let torque_gate = if self.inputs.throttle() > THROTTLE_IDLE {
            1.0
        } else {
            0.0
        };
        let asr_share = if moving {
            self.asr_share(speed, 1.0)
        } else {
            1.0
        };
        let demand = WheelDemand {
            wheel_torque_nm: d.wheel_torque_nm * torque_cut * torque_gate * asr_share,
            brake_force_n: d.brake_force_n,
            inertia_kg_m2: 0.0,
        };
        self.compute_wheel_forces(demand, speed, first_wheel_radius, dt, forces)
    }

    /// ASR: the slip of the fastest driven wheel (from the last step) sets the share of the drive
    /// torque that all driven wheels get. `direction` is 1 for a drive forwards, -1 backwards.
    pub(super) fn asr_share(&mut self, speed: f32, direction: f32) -> f32 {
        let worst_slip = self
            .driven_axles()
            .flat_map(|a| [&a.left_wheel, &a.right_wheel])
            .map(|w| aids::wheel_slip(w, speed) * direction)
            .fold(0.0_f32, f32::max);
        self.driver_aids.drive_share_for(worst_slip)
    }

    /// The driven axles of the head; all of them when no axle of any unit is marked driven.
    pub(super) fn driven_axles(&self) -> impl Iterator<Item = &AxleState> {
        let any_driven = self.axles.iter().any(|a| a.config.is_driven)
            || self
                .trailer_loads
                .iter()
                .any(|u| u.axles.iter().any(|a| a.is_driven));
        self.axles
            .iter()
            .filter(move |a| a.config.is_driven || !any_driven)
    }
}
