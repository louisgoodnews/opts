//! The depot service of a vehicle (M-0158): washing and tanking, allowed at a depot only, with
//! tanking taking a modelled time. Engine-agnostic: no Bevy types here.
//!
//! The wash reuses [`VehicleSurface::wash`] (M-0120) and the refill reuses [`FuelState::refill`]
//! (M-0123). The fill rate [`FILL_UNITS_PER_MIN`] is an OPTS model assumption, not an OMSI value.
//! Whether the player is at a depot is the caller's fact: the map has no depot place yet.

use serde::{Deserialize, Serialize};

use super::breakdown::STOPPED_BELOW_M_S;
use super::fuel::FuelState;
use super::surface::VehicleSurface;

/// Fill rate of a tank or store at the depot (capacity units per minute). OPTS assumption.
pub const FILL_UNITS_PER_MIN: f32 = 60.0;

/// Why a depot action is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepotRefusal {
    /// The vehicle is not at a depot.
    NotAtDepot,
    /// The vehicle moves faster than [`STOPPED_BELOW_M_S`].
    Moving,
}

/// Where the vehicle is for a depot action: at a depot or not, and its speed (metres per second,
/// either direction).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DepotContext {
    /// Whether the vehicle stands at a depot.
    pub at_depot: bool,
    /// The vehicle's speed in metres per second, the sign ignored.
    pub speed_m_s: f32,
}

impl DepotContext {
    /// Checks both rules: at a depot, and stopped.
    ///
    /// # Errors
    /// [`DepotRefusal::NotAtDepot`] first, then [`DepotRefusal::Moving`].
    pub fn check(self) -> Result<(), DepotRefusal> {
        if !self.at_depot {
            return Err(DepotRefusal::NotAtDepot);
        }
        if self.speed_m_s.abs() >= STOPPED_BELOW_M_S {
            return Err(DepotRefusal::Moving);
        }
        Ok(())
    }
}

/// The wash at a depot: the dirt goes to 0 and the wash is remembered at clock second `at`.
///
/// # Errors
/// Refused (surface unchanged) when the vehicle is not at a depot or moves.
pub fn wash(surface: &mut VehicleSurface, at: f32, ctx: DepotContext) -> Result<(), DepotRefusal> {
    ctx.check()?;
    surface.wash(at);
    Ok(())
}

/// A tanking in progress at a depot: the seconds still to go until the store is full.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Tanking {
    /// Seconds left; 0 once the store is full.
    pub seconds_left: f32,
}

impl Tanking {
    /// Starts tanking `fuel` at a depot. The time is the missing content over the fill rate.
    ///
    /// # Errors
    /// Refused when the vehicle is not at a depot or moves; `fuel` is not touched.
    pub fn start(fuel: &FuelState, ctx: DepotContext) -> Result<Self, DepotRefusal> {
        ctx.check()?;
        let missing = (fuel.capacity - fuel.content).max(0.0);
        Ok(Self {
            seconds_left: missing / FILL_UNITS_PER_MIN * 60.0,
        })
    }

    /// Advances the tanking by `dt` seconds. Returns `true` once it is done, and then the store
    /// is full.
    pub fn step(&mut self, fuel: &mut FuelState, dt: f32) -> bool {
        self.seconds_left = (self.seconds_left - dt.max(0.0)).max(0.0);
        if self.seconds_left <= 0.0 {
            fuel.refill();
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests;
