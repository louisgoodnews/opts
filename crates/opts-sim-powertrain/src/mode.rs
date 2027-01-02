//! Consumption modes of the traction battery (owner answer 6 of decision 0102).

use serde::{Deserialize, Serialize};

/// Multiplier of the change of charge in [`ConsumptionMode::Accelerated`] (OPTS assumption, the value the fuel
/// model of `opts-sim` uses).
pub const ACCELERATED_FACTOR: f64 = 10.0;

/// How the battery current changes the charge. The power limits are the same in every mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ConsumptionMode {
    /// The charge stays as it is. An empty battery still gives no power and a full one still takes none.
    Off,
    /// The charge follows the current.
    #[default]
    Realistic,
    /// The charge changes [`ACCELERATED_FACTOR`] times as fast, both when it falls and when it rises.
    Accelerated,
}

impl ConsumptionMode {
    /// Multiplier of the change of charge.
    #[must_use]
    pub fn factor(self) -> f64 {
        match self {
            Self::Off => 0.0,
            Self::Realistic => 1.0,
            Self::Accelerated => ACCELERATED_FACTOR,
        }
    }
}
