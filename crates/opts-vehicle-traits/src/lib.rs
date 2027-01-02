//! From what a vehicle file says to how the car-following model drives it.
//!
//! [`VehicleTraits`] holds plain numbers (the host reads them from the vehicle's files, see
//! `opts_core::formats::vehicles::AiProfile`); [`IdmFromTraits::from_traits`] maps them to
//! [`IdmParams`] with the constants of a [`Calibration`]. The crate stays free of files and
//! Bevy. Design and open questions: `docs/src/architecture/ai-vehicle-config.md`.
//!
//! The mapping is deliberately simple and clamped. The drive and brake constants are the ones
//! OMSI's own AI scripts use (`M_Wheel = Throttle · AI_M_gas_max · (1 − v / AI_v_max_erreich)`,
//! `Brakeforce = Brake · AI_F_brems_max`); how OMSI's engine-side driver uses them is not
//! measured ❓, so every number that is a *behaviour* choice lives in [`Calibration`].

use opts_car_following::{IdmParams, VehicleClass};

/// Kind of AI vehicle (`[ai_veh_type]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VehicleKind {
    /// A passenger car.
    Car,
    /// A cab.
    Cab,
    /// A bus.
    Bus,
    /// A truck.
    Truck,
}

/// What the files declare about one vehicle. `None` means "not declared": the mapping then
/// uses the defaults of the vehicle's class.
#[derive(Debug, Clone, PartialEq)]
pub struct VehicleTraits {
    /// `[ai_veh_type]`, when the file has it.
    pub kind: Option<VehicleKind>,
    /// The vehicle has a passenger cabin (a bus when `kind` is unknown).
    pub has_cabin: bool,
    /// Body length in metres.
    pub length: f64,
    /// Mass in kilograms.
    pub mass_kg: Option<f64>,
    /// Top speed in m/s (`AI_v_max`).
    pub top_speed: Option<f64>,
    /// Drive torque at full throttle (`AI_M_gas_max`).
    pub drive_torque: Option<f64>,
    /// Radius of the driven wheels in metres.
    pub wheel_radius: Option<f64>,
    /// Brake force at full brake in newtons (`AI_F_brems_max`).
    pub brake_force: Option<f64>,
    /// Brake multiplier (`[ai_brakeperformance]`), `1.0` when neutral.
    pub brake_performance: f64,
    /// Range the per-vehicle "rowdy" draw lies in (`[rowdy_factor]`), within `0..=1`.
    pub rowdy: (f64, f64),
    /// Distance (m) from the front bumper to the front axle, when the axles are known.
    pub front_overhang: Option<f64>,
    /// Distance (m) from the front axle to the rearmost axle, when the axles are known.
    pub wheelbase: Option<f64>,
}

impl Default for VehicleTraits {
    /// A vehicle the files say nothing about: a 4.4 m car on the class defaults.
    fn default() -> Self {
        Self {
            kind: None,
            has_cabin: false,
            length: 4.4,
            mass_kg: None,
            top_speed: None,
            drive_torque: None,
            wheel_radius: None,
            brake_force: None,
            brake_performance: 1.0,
            rowdy: (0.0, 1.0),
            front_overhang: None,
            wheelbase: None,
        }
    }
}

impl VehicleTraits {
    /// The vehicle class for lane restrictions: from `kind` when known, else a bus when it has
    /// a passenger cabin, a truck when it is longer than 7.5 m, otherwise a car.
    #[must_use]
    pub fn class(&self) -> VehicleClass {
        match self.kind {
            Some(VehicleKind::Car | VehicleKind::Cab) => VehicleClass::Car,
            Some(VehicleKind::Bus) => VehicleClass::Bus,
            Some(VehicleKind::Truck) => VehicleClass::Truck,
            None if self.has_cabin => VehicleClass::Bus,
            None if self.length > 7.5 => VehicleClass::Truck,
            None => VehicleClass::Car,
        }
    }
}

/// The behaviour constants of the mapping: choices about how a driver uses a vehicle, not data
/// of the vehicle. The defaults reproduce the literature values the traffic model has always
/// used for a typical car and lorry and are ❓ until measured against OMSI (Q-AI01).
#[derive(Debug, Clone, PartialEq)]
pub struct Calibration {
    /// Free-road speed (m/s) where a lane has no limit, before the driver's factor (hosts pass
    /// it to `crate::TrafficWorld::set_open_road_speed`).
    pub open_road_speed: f64,
    /// Half the width of the spread of the drivers' speed factor around 1 (`0.1` = ±10 %).
    pub speed_spread: f64,
    /// Top speed (m/s) when the file gives none: cars, then heavy vehicles.
    pub default_top_speed: (f64, f64),
    /// Lateral acceleration (m/s²) accepted in curves: cars, then buses and trucks.
    pub lat_accel: (f64, f64),
    /// Fraction of the available drive force a driver uses for normal acceleration.
    pub accel_fraction: f64,
    /// Fraction of the available brake force a driver uses for comfortable braking.
    pub comfort_brake_fraction: f64,
    /// Wheel radius used when the file gives none: cars, then heavy vehicles (m).
    pub default_wheel_radius: (f64, f64),
    /// Range of normal acceleration, m/s².
    pub accel_range: (f64, f64),
    /// Range of comfortable deceleration, m/s².
    pub comfort_range: (f64, f64),
    /// Range of the hardest deceleration, m/s² (the tyres' grip bounds the top).
    pub max_decel_range: (f64, f64),
    /// Time headway of cars and cabs, then of buses and trucks (s).
    pub headway: (f64, f64),
}

impl Default for Calibration {
    fn default() -> Self {
        Self {
            open_road_speed: 50.0 / 3.6,
            speed_spread: 0.1,
            default_top_speed: (130.0 / 3.6, 80.0 / 3.6),
            lat_accel: (2.5, 2.0),
            accel_fraction: 0.55,
            comfort_brake_fraction: 0.15,
            default_wheel_radius: (0.31, 0.5),
            accel_range: (0.5, 3.5),
            comfort_range: (1.0, 3.0),
            max_decel_range: (4.0, 9.0),
            headway: (1.5, 1.7),
        }
    }
}

fn clamp(v: f64, (lo, hi): (f64, f64)) -> f64 {
    v.clamp(lo, hi)
}

/// The mapping from traits to [`IdmParams`]. A trait, because the impl must live in this crate:
/// `VehicleTraits` and `Calibration` are defined here, while `IdmParams` is in `opts-car-following`.
pub trait IdmFromTraits: Sized {
    /// The driving parameters of the vehicle described by `traits` (see the impl for the mapping).
    #[must_use]
    fn from_traits(traits: &VehicleTraits, cal: &Calibration, roll: f64) -> Self;
}

impl IdmFromTraits for IdmParams {
    /// The driving parameters of the vehicle described by `traits`.
    ///
    /// `roll` is a uniform draw in `[0, 1)` that picks this vehicle's place in its rowdy range
    /// (the caller owns the random generator, so runs stay reproducible). Fields the traits do
    /// not give keep the defaults of the vehicle's class ([`IdmParams::default`] for cars,
    /// [`IdmParams::heavy`] otherwise). Speed limits are not part of the parameters: the driver
    /// applies its [`IdmParams::speed_factor`] to the limit of each lane it drives on.
    fn from_traits(traits: &VehicleTraits, cal: &Calibration, roll: f64) -> Self {
        let class = traits.class();
        let heavy = class != VehicleClass::Car;
        let mut p = if heavy {
            Self::heavy()
        } else {
            Self::default()
        };
        p.class = class;
        p.length = traits.length;
        // Axles: from the file, else the front axle 0.85 m behind the bumper and a wheelbase of
        // 0.6 × length (`docs/src/architecture/ai-traffic-kinematics.md`, §2).
        p.front_overhang = traits
            .front_overhang
            .filter(|o| o.is_finite() && *o >= 0.0 && *o < traits.length)
            .unwrap_or(0.85_f64.min(traits.length * 0.3));
        p.wheelbase = traits
            .wheelbase
            .filter(|l| l.is_finite() && *l > 0.5 && *l < traits.length)
            .unwrap_or(0.6 * traits.length)
            .max(0.5);
        p.time_headway = if heavy { cal.headway.1 } else { cal.headway.0 };

        // Speed: a factor on the limits, spread by this driver's rowdiness; the vehicle's own
        // top speed is the ceiling. Rowdier drivers also accept a little more in curves.
        let (lo, hi) = traits.rowdy;
        let rowdy = (lo + (hi - lo) * roll).clamp(0.0, 1.0);
        let spread = cal.speed_spread * (2.0 * rowdy - 1.0);
        p.speed_factor = 1.0 + spread;
        p.rowdy = rowdy;
        let top = if heavy {
            cal.default_top_speed.1
        } else {
            cal.default_top_speed.0
        };
        p.desired_speed = traits.top_speed.unwrap_or(top).max(0.5);
        let lat = if heavy {
            cal.lat_accel.1
        } else {
            cal.lat_accel.0
        };
        p.lat_accel = lat * (1.0 + 0.5 * spread);

        if let (Some(torque), Some(mass)) = (traits.drive_torque, traits.mass_kg) {
            let radius = traits.wheel_radius.unwrap_or(if heavy {
                cal.default_wheel_radius.1
            } else {
                cal.default_wheel_radius.0
            });
            let a = cal.accel_fraction * torque / (radius.max(0.1) * mass.max(1.0));
            p.max_accel = clamp(a, cal.accel_range);
        }
        if let (Some(force), Some(mass)) = (traits.brake_force, traits.mass_kg) {
            let per_kg = force * traits.brake_performance.max(0.1) / mass.max(1.0);
            p.comfort_decel = clamp(cal.comfort_brake_fraction * per_kg, cal.comfort_range);
            p.max_decel = clamp(per_kg, cal.max_decel_range);
        }
        p
    }
}

#[cfg(test)]
#[path = "tests/unit.rs"]
mod tests;
