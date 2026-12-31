//! Cabin climate model for auxiliary heater and HVAC (`M-0163`, GAP-17).
//!
//! Pure-Rust first-order thermal simulation tracking cabin air temperature (`Cabinair_Temp`) from
//! ambient temperature, heater setpoint, heater power state, and passenger count.

/// Cabin air thermal state and heater controls (temperatures in degrees Celsius).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CabinClimate {
    /// Outside ambient temperature (°C).
    pub ambient_c: f32,
    /// Target temperature when the auxiliary heater/HVAC is active (°C).
    pub setpoint_c: f32,
    /// Whether the auxiliary heater is currently switched on.
    pub heater_on: bool,
    /// Whether air conditioning (cooling) is currently switched on.
    pub ac_on: bool,
    /// Number of passengers warming the cabin.
    pub passengers: u32,
    /// Current cabin air temperature (°C).
    cabin_temp_c: f32,
}

impl Default for CabinClimate {
    fn default() -> Self {
        Self::new(10.0)
    }
}

impl CabinClimate {
    /// Create a cabin equilibrated at `ambient_c`.
    #[must_use]
    pub fn new(ambient_c: f32) -> Self {
        Self {
            ambient_c,
            setpoint_c: 21.0,
            heater_on: false,
            ac_on: false,
            passengers: 0,
            cabin_temp_c: ambient_c,
        }
    }

    /// Current cabin air temperature (°C), matching `Cabinair_Temp`.
    #[must_use]
    pub const fn cabin_temp_c(&self) -> f32 {
        self.cabin_temp_c
    }

    /// Advance the thermal model by `dt_s` seconds (first-order relaxation).
    pub fn step(&mut self, dt_s: f32) {
        if dt_s <= 0.0 {
            return;
        }
        // Each passenger adds modest body-heat equilibrium offset (capped at +6 °C).
        let passenger_offset = (self.passengers as f32 * 0.12).min(6.0);
        let passive_target = self.ambient_c + passenger_offset;
        let (target, rate_per_s) = if self.heater_on && self.ac_on {
            (self.setpoint_c, 0.03)
        } else if self.heater_on {
            (self.setpoint_c.max(passive_target), 0.03)
        } else if self.ac_on {
            (self.setpoint_c.min(passive_target), 0.03)
        } else {
            (passive_target, 0.01)
        };
        let alpha = (1.0 - (-rate_per_s * dt_s).exp()).clamp(0.0, 1.0);
        self.cabin_temp_c += (target - self.cabin_temp_c) * alpha;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heater_raises_cabin_temp_toward_setpoint() {
        let mut climate = CabinClimate::new(2.0);
        climate.setpoint_c = 22.0;
        climate.heater_on = true;
        let start = climate.cabin_temp_c();
        for _ in 0..60 {
            climate.step(1.0);
        }
        assert!(
            climate.cabin_temp_c() > start + 10.0,
            "expected heater to raise cabin temp, got {}",
            climate.cabin_temp_c()
        );
        assert!(climate.cabin_temp_c() <= climate.setpoint_c + 1e-3);
    }

    #[test]
    fn heater_off_relaxes_toward_ambient_plus_passengers() {
        let mut climate = CabinClimate::new(5.0);
        climate.passengers = 25;
        climate.heater_on = false;
        let start = climate.cabin_temp_c();
        for _ in 0..120 {
            climate.step(1.0);
        }
        assert!(climate.cabin_temp_c() > start);
        assert!(climate.cabin_temp_c() <= 8.0 + 1e-3);
    }

    #[test]
    fn ac_cools_cabin_temp_toward_setpoint() {
        let mut climate = CabinClimate::new(32.0);
        climate.setpoint_c = 20.0;
        climate.ac_on = true;
        let start = climate.cabin_temp_c();
        for _ in 0..60 {
            climate.step(1.0);
        }
        assert!(
            climate.cabin_temp_c() < start - 6.0,
            "expected AC to cool cabin temp, got {}",
            climate.cabin_temp_c()
        );
        assert!(climate.cabin_temp_c() >= climate.setpoint_c - 1e-3);
    }

    #[test]
    fn zero_or_negative_dt_is_a_noop() {
        let mut climate = CabinClimate::new(0.0);
        climate.heater_on = true;
        climate.step(0.0);
        climate.step(-5.0);
        assert_eq!(climate.cabin_temp_c(), 0.0);
    }
}
