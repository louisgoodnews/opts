//! The fuel readout of the player's vehicle (M-0123): the level and the low-level flag. There is
//! no readout when the vehicle has no fuel model or the consumption setting is `Off`.

use opts_bevy::VehicleController;
use opts_sim::vehicle::fuel::{FuelMode, FuelState};

/// The level of a fuel model, as the widgets show it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FuelHud {
    /// The level in percent (0 to 100).
    pub percent: f32,
    /// At or below the low-level threshold.
    pub low: bool,
}

/// The readout of a fuel model; `None` without a model or in mode `Off`.
#[must_use]
pub fn readout(fuel: Option<&FuelState>) -> Option<FuelHud> {
    let fuel = fuel.filter(|f| f.mode != FuelMode::Off)?;
    Some(FuelHud {
        percent: fuel.level() * 100.0,
        low: fuel.is_low(),
    })
}

/// The readout of a vehicle's fuel model.
#[must_use]
pub fn fuel_hud(controller: &VehicleController) -> Option<FuelHud> {
    readout(controller.sim.fuel.as_ref())
}

#[cfg(test)]
#[path = "fuel_hud/tests/unit.rs"]
mod tests;
