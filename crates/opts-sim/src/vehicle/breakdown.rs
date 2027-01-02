//! Breakdowns of the electrics (M-0157): an OPTS model of a failure the player must repair, behind
//! a setting that is off by default. Engine-agnostic: no Bevy types here.
//!
//! The decision and the choice of class are in `docs/src/simulation/breakdowns.md`. The model is
//! the failure state of one vehicle: the distance driven until the next fault, the fault flag
//! (written to the script variable `elec_failure_general` by the host) and the repair.
//!
//! The rate is an OPTS assumption, not an OMSI value: the options dialogue that holds the OMSI
//! breakdown levels is not in the corpus. The distance is drawn from a small seeded generator, so
//! a run with the same seed fails at the same metre and a replay agrees.

use serde::{Deserialize, Serialize};

/// Mean distance driven between two electrics faults (metres). An OPTS assumption.
pub const MEAN_DISTANCE_M: f32 = 150_000.0;

/// The script variable the host writes the fault flag to. The stock electrics script reads it and
/// keeps the main busbar off while it is set.
pub const ELECTRICS_FLAG_VAR: &str = "elec_failure_general";

/// Below this speed (metres per second, either direction) the vehicle counts as stopped, and only
/// then can it be repaired. The same rule as refuelling (M-0123).
pub const STOPPED_BELOW_M_S: f32 = 0.5;

/// Whether breakdowns happen at all (the setting `vehicle.breakdowns`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BreakdownMode {
    /// No faults. The default: a game that does not turn breakdowns on behaves as before.
    #[default]
    Off,
    /// The electrics of the player's vehicle can fail while it drives.
    On,
}

impl BreakdownMode {
    /// Whether faults happen.
    #[must_use]
    pub fn is_on(self) -> bool {
        self == Self::On
    }

    /// The settings value (`off` or `on`).
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::On => "on",
        }
    }

    /// Reads a settings value; anything other than `on` is [`BreakdownMode::Off`].
    #[must_use]
    pub fn parse(text: &str) -> Self {
        match text.trim().to_ascii_lowercase().as_str() {
            "on" => Self::On,
            _ => Self::Off,
        }
    }
}

/// The electrics failure state of one vehicle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ElectricsFault {
    /// Distance still to drive before the next fault (metres). Frozen while the fault stands.
    distance_left_m: f32,
    /// The electrics are down until repaired.
    failed: bool,
    /// State of the seeded generator (SplitMix64).
    rng: u64,
}

impl ElectricsFault {
    /// A healthy vehicle whose faults follow from `seed`.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let mut fault = Self {
            distance_left_m: 0.0,
            failed: false,
            rng: seed,
        };
        fault.distance_left_m = fault.draw_distance();
        fault
    }

    /// Whether the electrics are down.
    #[must_use]
    pub fn is_failed(&self) -> bool {
        self.failed
    }

    /// Distance still to drive before the next fault (metres, 0 while the fault stands).
    #[must_use]
    pub fn distance_left_m(&self) -> f32 {
        self.distance_left_m
    }

    /// The value of the fault flag (`elec_failure_general`): 1 while the electrics are down.
    #[must_use]
    pub fn flag(&self) -> f32 {
        if self.failed {
            1.0
        } else {
            0.0
        }
    }

    /// Counts `distance_m` metres driven. Returns `true` when this distance brought the fault.
    /// Nothing changes while the electrics are down, or for a distance that is not positive.
    pub fn advance(&mut self, distance_m: f32) -> bool {
        if self.failed || distance_m.is_nan() || distance_m <= 0.0 {
            return false;
        }
        self.distance_left_m -= distance_m;
        if self.distance_left_m > 0.0 {
            return false;
        }
        self.distance_left_m = 0.0;
        self.failed = true;
        true
    }

    /// The repair: the electrics work again and the next fault is drawn. Does nothing while the
    /// electrics are fine.
    pub fn repair(&mut self) {
        if !self.failed {
            return;
        }
        self.failed = false;
        self.distance_left_m = self.draw_distance();
    }

    /// A distance from 0 to twice [`MEAN_DISTANCE_M`] (so the mean is the mean distance).
    fn draw_distance(&mut self) -> f32 {
        let unit = self.next_unit().max(f32::EPSILON);
        unit * 2.0 * MEAN_DISTANCE_M
    }

    /// The next number in `[0, 1)` from SplitMix64.
    fn next_unit(&mut self) -> f32 {
        self.rng = self.rng.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        // The top 24 bits are exact in an f32 mantissa.
        ((z >> 40) as f32) / 16_777_216.0
    }
}

#[cfg(test)]
#[path = "breakdown/tests/unit.rs"]
mod tests;
