//! Pantograph and overhead-line power collection model (`M-0162`, GAP-10).
//!
//! Pure-Rust state machine for trams, light-rail vehicles, and trolleybuses drawing power from
//! an energized overhead wire (catenary). Delivers zero power whenever the pantograph is not
//! fully raised or no energized wire is present.

/// Lifecycle state of a roof-mounted pantograph or trolley-pole collector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PantographState {
    /// Fully stowed on the roof (no wire contact).
    #[default]
    Lowered,
    /// Moving upward toward the wire.
    Raising,
    /// Fully raised and eligible for wire contact.
    Raised,
    /// Moving downward toward the roof.
    Lowering,
}

/// Pantograph extension state and overhead-line contact readout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pantograph {
    /// Current state of the collector.
    pub state: PantographState,
    /// Normalized extension (`0.0` lowered .. `1.0` raised).
    extension: f32,
    /// Raise/lower travel rate (`1.0 / travel_time_s`).
    rate_per_s: f32,
    /// Last measured line voltage (V).
    line_voltage_v: f32,
}

impl Default for Pantograph {
    fn default() -> Self {
        Self::new(2.5)
    }
}

impl Pantograph {
    /// Create a lowered pantograph with a full-travel duration of `travel_time_s` seconds.
    #[must_use]
    pub fn new(travel_time_s: f32) -> Self {
        let travel = travel_time_s.max(0.1);
        Self {
            state: PantographState::Lowered,
            extension: 0.0,
            rate_per_s: 1.0 / travel,
            line_voltage_v: 0.0,
        }
    }

    /// Command the pantograph to raise toward the wire.
    pub fn raise(&mut self) {
        if self.state != PantographState::Raised {
            self.state = PantographState::Raising;
        }
    }

    /// Command the pantograph to lower back onto the roof.
    pub fn lower(&mut self) {
        if self.state != PantographState::Lowered {
            self.state = PantographState::Lowering;
        }
    }

    /// Current normalized extension (`0.0..=1.0`).
    #[must_use]
    pub const fn extension(&self) -> f32 {
        self.extension
    }

    /// Last measured line voltage (V).
    #[must_use]
    pub const fn line_voltage_v(&self) -> f32 {
        self.line_voltage_v
    }

    /// Advance the raise/lower motion by `dt_s` seconds.
    pub fn step(&mut self, dt_s: f32) {
        if dt_s <= 0.0 {
            return;
        }
        match self.state {
            PantographState::Raising => {
                self.extension = (self.extension + self.rate_per_s * dt_s).clamp(0.0, 1.0);
                if self.extension >= 1.0 {
                    self.state = PantographState::Raised;
                }
            }
            PantographState::Lowering => {
                self.extension = (self.extension - self.rate_per_s * dt_s).clamp(0.0, 1.0);
                if self.extension <= 0.0 {
                    self.state = PantographState::Lowered;
                }
            }
            PantographState::Raised | PantographState::Lowered => {}
        }
    }

    /// Compute available traction power (W) from the overhead wire.
    ///
    /// Returns `0.0` unless the pantograph is [`PantographState::Raised`], `wire_present` is
    /// `true`, and `wire_voltage_v > 0.0`.
    #[must_use]
    pub fn available_power_w(
        &mut self,
        wire_present: bool,
        wire_voltage_v: f32,
        max_power_w: f32,
    ) -> f32 {
        let energized =
            wire_present && self.state == PantographState::Raised && wire_voltage_v > 0.0;
        if energized {
            self.line_voltage_v = wire_voltage_v;
            max_power_w.max(0.0)
        } else {
            self.line_voltage_v = 0.0;
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_contact_or_lowered_gives_zero_power() {
        let mut panto = Pantograph::new(2.0);
        assert_eq!(panto.available_power_w(true, 750.0, 480_000.0), 0.0);
        assert_eq!(panto.line_voltage_v(), 0.0);

        panto.raise();
        panto.step(1.0);
        assert_eq!(panto.state, PantographState::Raising);
        assert_eq!(panto.available_power_w(true, 750.0, 480_000.0), 0.0);

        panto.step(1.0);
        assert_eq!(panto.state, PantographState::Raised);
        assert_eq!(panto.available_power_w(false, 750.0, 480_000.0), 0.0);
        assert_eq!(panto.available_power_w(true, 0.0, 480_000.0), 0.0);
    }

    #[test]
    fn raised_with_energized_wire_delivers_power() {
        let mut panto = Pantograph::new(2.0);
        panto.raise();
        panto.step(2.5);
        assert_eq!(panto.state, PantographState::Raised);
        assert_eq!(panto.available_power_w(true, 750.0, 480_000.0), 480_000.0);
        assert_eq!(panto.line_voltage_v(), 750.0);

        panto.lower();
        panto.step(0.5);
        assert_eq!(panto.state, PantographState::Lowering);
        assert_eq!(panto.available_power_w(true, 750.0, 480_000.0), 0.0);
        panto.step(2.0);
        assert_eq!(panto.state, PantographState::Lowered);
    }

    #[test]
    fn zero_or_negative_dt_is_a_noop() {
        let mut panto = Pantograph::new(2.0);
        panto.raise();
        panto.step(0.0);
        panto.step(-1.0);
        assert_eq!(panto.extension(), 0.0);
    }
}
