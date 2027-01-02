//! the forces of a step: drive torque and brake force at the wheels, and the wheel forces.

use super::drive::WheelDemand;
use super::*;
use crate::vehicle::wheels::WheelTorques;

impl VehicleSimulation {
    /// Puts the drive torque and the brake force of `d` on the wheels and writes the resulting
    /// forces. Returns whether the wheel model ran; at standstill the tyres only hold or push.
    pub(super) fn compute_wheel_forces(
        &mut self,
        d: WheelDemand,
        speed: f32,
        first_wheel_radius: f32,
        dt: f32,
        forces: &mut DrivetrainForces,
    ) -> bool {
        let mu = self.road_friction;
        if speed.abs() > STANDSTILL_M_S {
            forces.tractive_force_n = self.step_wheels(d, speed, dt);
            forces.braking_force_n = 0.0;
            self.wheels_spinning = true;
            true
        } else {
            let (driven_n, braked_n) = self.friction_loads_n();
            let (drive_limit, brake_limit) = (mu * driven_n, mu * braked_n);
            let driven_radius = self
                .axles
                .iter()
                .find(|a| a.config.is_driven)
                .map_or(first_wheel_radius, |a| a.config.wheel_diameter_m * 0.5)
                .max(0.1);
            forces.tractive_force_n =
                (d.wheel_torque_nm / driven_radius).clamp(-drive_limit, drive_limit);
            // The drivetrain's hold (the parking brake) stays on at standstill: the demanded
            // brake adds to it, it does not replace it (OPTS-151).
            let hold_n = forces.braking_force_n;
            forces.braking_force_n = d.brake_force_n.max(hold_n).clamp(0.0, brake_limit);
            self.roll_wheels(speed);
            false
        }
    }

    /// Sets every wheel of the head to the rolling speed of the vehicle.
    pub(super) fn roll_wheels(&mut self, speed: f32) {
        for axle in &mut self.axles {
            for w in [&mut axle.left_wheel, &mut axle.right_wheel] {
                w.angular_velocity_rad_s = speed / w.rolling_radius_m.max(0.1);
            }
        }
    }

    /// Advances the wheels of the head's axles under the drive torque and brake force of `d` and
    /// returns the sum of their longitudinal tyre forces (N). The torque goes to the driven
    /// wheels (all of them when no axle is marked driven) in equal parts, the brake force to the
    /// head's axles in proportion to their rated force.
    pub(super) fn step_wheels(&mut self, d: WheelDemand, speed: f32, dt: f32) -> f32 {
        let mu = self.road_friction;
        let unit_driven = self
            .trailer_loads
            .iter()
            .flat_map(|u| u.axles.iter())
            .filter(|a| a.is_driven)
            .count();
        let any_driven = self.axles.iter().any(|a| a.config.is_driven) || unit_driven > 0;
        let driven_wheels = (self
            .axles
            .iter()
            .filter(|a| a.config.is_driven || !any_driven)
            .count()
            + unit_driven)
            * 2;
        let torque_each = d.wheel_torque_nm / driven_wheels.max(1) as f32;
        let inertia_each = d.inertia_kg_m2 / driven_wheels.max(1) as f32;
        let rated_head: f32 = self.axles.iter().map(|a| a.config.max_force_n).sum();
        let rated_all: f32 = rated_head
            + self
                .trailer_loads
                .iter()
                .flat_map(|u| u.axles.iter())
                .map(|a| a.rated_n)
                .sum::<f32>();
        let head_brake_n = if rated_all > 0.0 {
            d.brake_force_n * rated_head / rated_all
        } else {
            0.0
        };
        let mut total = 0.0;
        let axle_count = self.axles.len().max(1) as f32;
        for (n, axle) in self.axles.iter_mut().enumerate() {
            let (drive_nm, geared_inertia_kg_m2) = if axle.config.is_driven || !any_driven {
                (torque_each, inertia_each)
            } else {
                (0.0, 0.0)
            };
            let share = if rated_head > 0.0 {
                axle.config.max_force_n / rated_head
            } else {
                1.0 / axle_count
            };
            for (side, w) in [&mut axle.left_wheel, &mut axle.right_wheel]
                .into_iter()
                .enumerate()
            {
                // ABS: the wheel's brake share from its slip at the start of the step.
                let index = 2 * n + side;
                let aid_share =
                    self.driver_aids
                        .brake_share_for(index, aids::wheel_slip(w, speed), speed);
                let r = w.rolling_radius_m.max(0.1);
                let brake_nm = head_brake_n * share * 0.5 * r * aid_share;
                let load = w.vertical_load_n;
                let torques = WheelTorques {
                    drive_nm,
                    brake_nm,
                    geared_inertia_kg_m2,
                };
                let st = wheels::step_geared_wheel(w, torques, load, speed, mu, dt);
                total += st.force_n;
            }
        }
        self.add_trailer_forces(total, d, torque_each, head_brake_n, speed)
    }

    /// Adds the tyre forces of the following units to `total`: the driven axles of an articulated
    /// bus hang in its second unit, and the tyre carries the torque as far as its load allows; the
    /// units' brake share goes as far as their tyres carry it.
    fn add_trailer_forces(
        &self,
        mut total: f32,
        d: WheelDemand,
        torque_each: f32,
        head_brake_n: f32,
        speed: f32,
    ) -> f32 {
        let mu = self.road_friction;
        let r_unit = self
            .axles
            .first()
            .map_or(0.49, |a| a.left_wheel.rolling_radius_m)
            .max(0.1);
        for unit in &self.trailer_loads {
            for (axle, load) in unit.axles.iter().zip(unit.axle_loads_n()) {
                if axle.is_driven {
                    let limit = mu * load;
                    total += (2.0 * torque_each / r_unit).clamp(-limit, limit);
                }
            }
        }
        let trailer_brake_n = d.brake_force_n - head_brake_n;
        if trailer_brake_n > 0.0 {
            let loads: f32 = self
                .trailer_loads
                .iter()
                .flat_map(|u| u.axle_loads_n())
                .sum();
            total -= speed.signum() * trailer_brake_n.min(mu * loads);
        }
        total
    }
}
