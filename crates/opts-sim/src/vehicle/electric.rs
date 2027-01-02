//! The electric drive of a vehicle that states its data (OPTS-363, decision 0102, slice 2): the
//! model of `opts-sim-powertrain` with its state, and the driver's pedals as its demand.
//!
//! The charge has one owner, [`ElectricDrive`]. The fuel model ([`FuelState`]) shows it as a share
//! of the usable charge window, so the HUD, the refuel action, the control protocol and the `fuel`
//! section of a save work without knowing the drive: when something else has written the content
//! of the fuel model since the last step, the drive takes that level over.

use opts_sim_powertrain::{CheckedSpec, DriveOutputs, DriveSpec, DriveState, SpecError};
use serde::{Deserialize, Serialize};

use super::fuel::{FuelKind, FuelState};
use super::VehicleSimulation;

mod step;

pub(super) use step::DriverDemand;

/// A traction battery, inverter and motor fitted to a vehicle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ElectricDrive {
    spec: CheckedSpec,
    state: DriveState,
    auxiliary_load_w: f64,
    /// What the drive did in the last step.
    outputs: Option<DriveOutputs>,
    /// The content last written to the fuel model; another value there was set from outside.
    shown: Option<f32>,
}

impl ElectricDrive {
    /// A drive at rest. `level` is the share of the usable charge (0 to 1), `auxiliary_load_w` the
    /// constant load of the auxiliaries (W).
    ///
    /// # Errors
    ///
    /// Returns the first value of `spec` that is not valid.
    pub fn new(spec: DriveSpec, level: f32, auxiliary_load_w: f32) -> Result<Self, SpecError> {
        let spec = spec.check()?;
        let state = DriveState::new(&spec, 0.0);
        let mut drive = Self {
            spec,
            state,
            auxiliary_load_w: f64::from(auxiliary_load_w),
            outputs: None,
            shown: None,
        };
        drive.set_level(level);
        Ok(drive)
    }

    /// The data of the drive.
    #[must_use]
    pub fn spec(&self) -> &DriveSpec {
        self.spec.get()
    }

    /// Charge, voltages and motor torque.
    #[must_use]
    pub fn state(&self) -> &DriveState {
        &self.state
    }

    /// Powers, currents, losses and the active limit of the last step; `None` before the first.
    #[must_use]
    pub fn outputs(&self) -> Option<&DriveOutputs> {
        self.outputs.as_ref()
    }

    /// The usable charge that is left, as a share of the charge window (0 to 1).
    #[must_use]
    pub fn level(&self) -> f32 {
        let battery = &self.spec().battery;
        let window = battery.max_charge - battery.min_charge;
        ((self.state.charge - battery.min_charge) / window).clamp(0.0, 1.0) as f32
    }

    /// Sets the usable charge as a share of the charge window; a value that is not finite is
    /// ignored.
    pub fn set_level(&mut self, level: f32) {
        if !level.is_finite() {
            return;
        }
        let battery = &self.spec().battery;
        let window = battery.max_charge - battery.min_charge;
        self.state.charge = battery.min_charge + window * f64::from(level.clamp(0.0, 1.0));
    }

    /// Inertia of the rotor seen from the wheels (kg·m²).
    pub(super) fn inertia_at_wheels(&self) -> f32 {
        self.spec().inertia_at_wheels() as f32
    }

    /// Writes the charge into the fuel model: an electric store of the usable ampere hours.
    fn show(&mut self, fuel: &mut FuelState) {
        let battery = &self.spec().battery;
        let usable_ah = battery.capacity_ah * (battery.max_charge - battery.min_charge);
        fuel.kind = FuelKind::Electric;
        fuel.capacity = (usable_ah as f32).max(1.0);
        fuel.set_level(self.level());
        self.shown = Some(fuel.content);
    }
}

impl VehicleSimulation {
    /// Fits an electric drive with the usable charge `level` (0 to 1) and a constant auxiliary
    /// load (W). The fuel model becomes the display of its charge and keeps its consumption mode.
    ///
    /// # Errors
    ///
    /// Returns the first value of `spec` that is not valid; the vehicle is then unchanged.
    pub fn fit_electric_drive(
        &mut self,
        spec: DriveSpec,
        level: f32,
        auxiliary_load_w: f32,
    ) -> Result<(), SpecError> {
        let mut drive = ElectricDrive::new(spec, level, auxiliary_load_w)?;
        let mut fuel = FuelState::full(FuelKind::Electric, 1.0);
        fuel.mode = self.fuel.as_ref().map_or(fuel.mode, |f| f.mode);
        drive.show(&mut fuel);
        self.fuel = Some(fuel);
        self.electric = Some(drive);
        Ok(())
    }
}

#[cfg(test)]
#[path = "electric/tests/unit.rs"]
mod tests;

#[cfg(test)]
#[path = "electric/tests/charge.rs"]
mod charge_tests;

#[cfg(test)]
#[path = "electric/tests/braking.rs"]
mod braking_tests;
