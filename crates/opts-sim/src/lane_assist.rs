//! Hint-only lane-keeping assistant for the player's bus (ISS-195, decision 0087).
//!
//! Pure logic, decoupled from Bevy:
//! - Default off; toggled by the driver (key `I`).
//! - Active at 20 km/h or above.
//! - Hint only: never overrides or injects steering.
//! - Lateral offset is measured from the `[path]` spline centre line (`+` = left, `-` = right).
//! - The drift threshold is caller-supplied until the `[path]` width check sets a default.

/// Minimum speed (km/h) at which the lane hint evaluates drift (decision 0087).
pub const MIN_SPEED_KMH: f32 = 20.0;

/// Minimum speed (m/s) at which the lane hint evaluates drift.
pub const MIN_SPEED_MPS: f32 = MIN_SPEED_KMH / 3.6;

/// Hint produced by [`LaneAssist::evaluate`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LaneHint {
    /// Assistant is switched off.
    Off,
    /// Assistant is on, but speed is below [`MIN_SPEED_KMH`].
    BelowMinSpeed,
    /// Vehicle is within the allowed lateral distance from the lane centre.
    Centered,
    /// Vehicle drifted left of the lane centre by the given metres (`> 0.0`).
    DriftLeft(f32),
    /// Vehicle drifted right of the lane centre by the given metres (`> 0.0`).
    DriftRight(f32),
}

/// Hint-only lane-keeping assistant state (default off).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LaneAssist {
    enabled: bool,
}

impl LaneAssist {
    /// Creates a disabled lane-keeping assistant.
    #[must_use]
    pub const fn new() -> Self {
        Self { enabled: false }
    }

    /// Returns `true` when the assistant is switched on.
    #[must_use]
    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Toggles the assistant on or off and returns the new state.
    pub fn toggle(&mut self) -> bool {
        self.enabled = !self.enabled;
        self.enabled
    }

    /// Computes the drift threshold (m) from a `[path]` lane width (`sli.md` field 4) and the
    /// vehicle width as half the lateral clearance, clamped to `>= 0.0`.
    #[must_use]
    pub fn threshold_from_lane_width(lane_width_m: f32, vehicle_width_m: f32) -> f32 {
        ((lane_width_m - vehicle_width_m) * 0.5).max(0.0)
    }

    /// Evaluates the lane hint for the given signed lateral offset (m, `+` = left, `-` = right),
    /// current speed (m/s), and drift threshold (m). Never modifies steering.
    #[must_use]
    pub fn evaluate(
        &self,
        lateral_offset_m: f32,
        current_speed_mps: f32,
        threshold_m: f32,
    ) -> LaneHint {
        if !self.enabled {
            return LaneHint::Off;
        }
        if current_speed_mps < MIN_SPEED_MPS {
            return LaneHint::BelowMinSpeed;
        }
        let threshold = threshold_m.max(0.0);
        if lateral_offset_m > threshold {
            LaneHint::DriftLeft(lateral_offset_m)
        } else if lateral_offset_m < -threshold {
            LaneHint::DriftRight(-lateral_offset_m)
        } else {
            LaneHint::Centered
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_off_and_gates_on_min_speed() {
        let mut assist = LaneAssist::new();
        assert!(!assist.is_enabled());
        assert_eq!(assist.evaluate(1.0, 40.0 / 3.6, 0.3), LaneHint::Off);

        assert!(assist.toggle());
        assert_eq!(
            assist.evaluate(1.0, 19.9 / 3.6, 0.3),
            LaneHint::BelowMinSpeed
        );
        assert!(!assist.toggle());
        assert_eq!(assist.evaluate(1.0, 40.0 / 3.6, 0.3), LaneHint::Off);
    }

    #[test]
    fn reports_centered_or_drift_side_without_steering() {
        let mut assist = LaneAssist::new();
        assist.toggle();
        let speed = 50.0 / 3.6;
        assert_eq!(assist.evaluate(0.25, speed, 0.3), LaneHint::Centered);
        assert_eq!(assist.evaluate(-0.3, speed, 0.3), LaneHint::Centered);
        assert_eq!(assist.evaluate(0.45, speed, 0.3), LaneHint::DriftLeft(0.45));
        assert_eq!(assist.evaluate(-0.5, speed, 0.3), LaneHint::DriftRight(0.5));
    }

    #[test]
    fn threshold_from_lane_width_computes_half_clearance() {
        let t = LaneAssist::threshold_from_lane_width(3.25, 2.55);
        assert!((t - 0.35).abs() < 1e-5, "got {t}");
        assert_eq!(LaneAssist::threshold_from_lane_width(2.4, 2.55), 0.0);
    }
}
