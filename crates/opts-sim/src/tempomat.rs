//! Tempomat (cruise control) state machine and throttle controller (ISS-194, decision 0086).
//!
//! Pure simulation logic, decoupled from Bevy:
//! - Engages at 20 km/h or above in [`GearPosition::Drive`].
//! - Throttle-only speed hold (no downhill braking).
//! - Cancelled by service brake, throttle, a second press of the hold key (`K`), or leaving Drive.

use crate::GearPosition;

/// Minimum speed (km/h) required to engage the tempomat (decision 0086).
pub const MIN_ENGAGE_SPEED_KMH: f32 = 20.0;

/// Minimum speed (m/s) required to engage the tempomat.
pub const MIN_ENGAGE_SPEED_MPS: f32 = MIN_ENGAGE_SPEED_KMH / 3.6;

/// Proportional gain of the speed-hold controller.
const KP: f32 = 0.35;

/// Integral gain of the speed-hold controller.
const KI: f32 = 0.08;

/// Anti-windup bound on the accumulated speed error (m/s · s).
const MAX_INTEGRAL: f32 = 12.5;

/// Headless tempomat (cruise control) state for one road vehicle.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tempomat {
    target_speed_mps: Option<f32>,
    integral: f32,
}

impl Tempomat {
    /// Creates an inactive tempomat.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            target_speed_mps: None,
            integral: 0.0,
        }
    }

    /// Target speed in m/s when engaged, or `None` when inactive.
    #[must_use]
    pub const fn target_speed_mps(&self) -> Option<f32> {
        self.target_speed_mps
    }

    /// Target speed in km/h when engaged, or `None` when inactive.
    #[must_use]
    pub fn target_speed_kmh(&self) -> Option<f32> {
        self.target_speed_mps.map(|v| v * 3.6)
    }

    /// Returns `true` while holding a target speed.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.target_speed_mps.is_some()
    }

    /// Immediately cancels the hold and clears the controller state.
    pub fn cancel(&mut self) {
        self.target_speed_mps = None;
        self.integral = 0.0;
    }

    /// Handles a press of the tempomat key (`K`).
    ///
    /// Cancels when already active; otherwise engages at `current_speed_mps` only when in
    /// [`GearPosition::Drive`] at or above [`MIN_ENGAGE_SPEED_KMH`]. Returns the new active state.
    pub fn toggle(&mut self, current_speed_mps: f32, gear: GearPosition) -> bool {
        if self.is_active() {
            self.cancel();
            return false;
        }
        if gear == GearPosition::Drive && current_speed_mps >= MIN_ENGAGE_SPEED_MPS {
            self.target_speed_mps = Some(current_speed_mps);
            self.integral = 0.0;
            true
        } else {
            false
        }
    }

    /// Advances the controller by `dt` seconds and returns the commanded throttle `[0.0, 1.0]`.
    ///
    /// Returns `None` when inactive or when cancelled by brake, throttle, or non-Drive gear.
    pub fn update(
        &mut self,
        current_speed_mps: f32,
        gear: GearPosition,
        throttle_pressed: bool,
        brake_pressed: bool,
        dt: f32,
    ) -> Option<f32> {
        let target = self.target_speed_mps?;
        if gear != GearPosition::Drive || throttle_pressed || brake_pressed {
            self.cancel();
            return None;
        }
        let error = target - current_speed_mps;
        if dt > 0.0 {
            self.integral = (self.integral + error * dt).clamp(-MAX_INTEGRAL, MAX_INTEGRAL);
        }
        let throttle = (KP * error + KI * self.integral).clamp(0.0, 1.0);
        Some(throttle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engages_only_in_drive_at_or_above_20_kmh() {
        let mut t = Tempomat::new();
        assert!(!t.toggle(19.9 / 3.6, GearPosition::Drive));
        assert!(!t.is_active());

        assert!(!t.toggle(40.0 / 3.6, GearPosition::Neutral));
        assert!(!t.toggle(40.0 / 3.6, GearPosition::Reverse));
        assert!(!t.is_active());

        assert!(t.toggle(20.0 / 3.6, GearPosition::Drive));
        assert_eq!(
            t.target_speed_kmh().map(|v| (v * 10.0).round()),
            Some(200.0)
        );
    }

    #[test]
    fn brake_throttle_second_press_and_neutral_cancel_hold() {
        let speed = 50.0 / 3.6;

        let mut t = Tempomat::new();
        assert!(t.toggle(speed, GearPosition::Drive));
        assert_eq!(
            t.update(speed, GearPosition::Drive, false, true, 0.05),
            None
        );
        assert!(!t.is_active());

        assert!(t.toggle(speed, GearPosition::Drive));
        assert_eq!(
            t.update(speed, GearPosition::Drive, true, false, 0.05),
            None
        );
        assert!(!t.is_active());

        assert!(t.toggle(speed, GearPosition::Drive));
        assert!(!t.toggle(speed, GearPosition::Drive));
        assert!(!t.is_active());

        assert!(t.toggle(speed, GearPosition::Drive));
        assert_eq!(
            t.update(speed, GearPosition::Neutral, false, false, 0.05),
            None
        );
        assert!(!t.is_active());
    }

    #[test]
    fn downhill_overspeed_commands_zero_throttle_and_level_road_holds_speed() {
        let target = 50.0 / 3.6;
        let mut t = Tempomat::new();
        assert!(t.toggle(target, GearPosition::Drive));
        assert_eq!(
            t.update(target + 3.0, GearPosition::Drive, false, false, 0.1),
            Some(0.0)
        );

        let mut speed = target;
        let dt = 0.05_f32;
        for _ in 0..200 {
            let throttle = t
                .update(speed, GearPosition::Drive, false, false, dt)
                .expect("remains active");
            let accel = throttle * 1.8 - 0.012 * speed - 0.0005 * speed * speed;
            speed += accel * dt;
        }
        let err_kmh = (speed - target).abs() * 3.6;
        assert!(
            err_kmh < 0.5,
            "speed drift {err_kmh:.3} km/h exceeded 0.5 km/h"
        );
    }
}
