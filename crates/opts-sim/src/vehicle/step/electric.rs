//! The electric drive in a step (decision 0102, slice 2): the pedals and the wheels in, drive or
//! brake torque of the motor and the force of the service brake out.

use super::drive::{WheelDemand, THROTTLE_IDLE};
use super::*;
use crate::vehicle::electric::DriverDemand;
use crate::vehicle::inputs::GearPosition;

/// Brake pedal position below which it counts as released, as in `VehicleInputs::is_braking`.
const PEDAL_IDLE: f32 = 0.001;

/// `value`, or 0 at or below `idle`.
fn beyond(value: f32, idle: f32) -> f32 {
    if value > idle {
        value
    } else {
        0.0
    }
}

impl VehicleSimulation {
    /// Steps the electric drive and the service brake. The motor brakes first and the service
    /// brake fills the rest of the pedal; the parking brake in `forces` comes on top.
    pub(super) fn electric_demand(
        &mut self,
        speed: f32,
        first_wheel_radius: f32,
        dt: f32,
        forces: &DrivetrainForces,
    ) -> WheelDemand {
        let (radius, wheel_speed) = self.driven_wheel_motion(speed, first_wheel_radius);
        let direction = match self.inputs.gear() {
            GearPosition::Neutral => 0.0,
            GearPosition::Reverse => -1.0,
            GearPosition::Drive | GearPosition::Forward(_) => 1.0,
        };
        let demand = DriverDemand {
            direction,
            accelerator: beyond(self.inputs.throttle(), THROTTLE_IDLE),
            pedal: beyond(self.inputs.service_brake(), PEDAL_IDLE),
            wheel_speed_rad_s: wheel_speed,
            // ASR acts before the drive step, so the battery pays only for torque that is applied.
            traction_share: self.asr_share(speed, direction),
            regeneration_allowed: !self.driver_aids.abs_acts(),
        };
        let Some(drive) = self.electric.as_mut() else {
            return WheelDemand {
                wheel_torque_nm: 0.0,
                brake_force_n: forces.braking_force_n,
                inertia_kg_m2: 0.0,
            };
        };
        let torques = drive.step(&demand, self.fuel.as_mut(), dt);
        let inertia_kg_m2 = drive.inertia_at_wheels();

        // No tyre limit here: the wheel model finds it, and ABS keeps the wheels from locking.
        let (capacities, _) = self.brake_axles();
        let full_n: f32 = capacities.iter().sum();
        self.brakes.size_for(full_n / BRAKE_FACTOR);
        let pressure = torques.friction_nm / radius / full_n.max(1.0);
        let service_n = self.brakes.step(pressure, &capacities, &[], dt);
        WheelDemand {
            wheel_torque_nm: torques.motor_nm,
            brake_force_n: service_n + forces.braking_force_n,
            inertia_kg_m2,
        }
    }

    /// Radius (m) and mean rotation (rad/s) of the head's driven wheels. The rolling speed counts
    /// at standstill and when only a following unit is driven, whose wheels do not turn on their own.
    fn driven_wheel_motion(&self, speed: f32, first_wheel_radius: f32) -> (f32, f32) {
        let (mut count, mut turning) = (0.0_f32, 0.0_f32);
        for axle in self.driven_axles() {
            turning += axle.left_wheel.angular_velocity_rad_s;
            turning += axle.right_wheel.angular_velocity_rad_s;
            count += 2.0;
        }
        let radius = self
            .driven_axles()
            .next()
            .map_or(first_wheel_radius, |a| a.left_wheel.rolling_radius_m)
            .max(0.1);
        if count > 0.0 && speed.abs() > STANDSTILL_M_S {
            (radius, turning / count)
        } else {
            (radius, speed / radius)
        }
    }
}
