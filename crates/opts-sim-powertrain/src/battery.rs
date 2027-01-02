//! Traction battery: open-circuit voltage over the charge, a series resistance and one resistor-capacitor pair.

use serde::{Deserialize, Serialize};

use crate::error::{positive, within, SpecError};
use crate::ConsumptionMode;

/// One point of the cell table.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CellPoint {
    /// State of charge, 0 to 1.
    pub charge: f64,
    /// Open-circuit voltage of one cell (V).
    pub voltage: f64,
}

/// Data of a traction battery.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BatterySpec {
    /// Cells in series.
    pub cells: u32,
    /// Capacity (Ah).
    pub capacity_ah: f64,
    /// Open-circuit voltage of a cell over the charge, rising from charge 0 to 1.
    pub cell_table: Vec<CellPoint>,
    /// Series resistance `R0` of the whole battery (ohm).
    pub series_resistance: f64,
    /// Resistance of the slow voltage drop (ohm).
    pub polarisation_resistance: f64,
    /// Time constant of the slow voltage drop (s).
    pub polarisation_time: f64,
    /// Highest discharge current (A).
    pub max_discharge_current: f64,
    /// Highest charge current (A), as a positive number.
    pub max_charge_current: f64,
    /// Lowest terminal voltage (V).
    pub min_voltage: f64,
    /// Highest terminal voltage (V).
    pub max_voltage: f64,
    /// Charge at which the battery counts as empty, 0 to 1.
    pub min_charge: f64,
    /// Charge at which the battery counts as full, 0 to 1.
    pub max_charge: f64,
}

/// The terminal power the battery can handle now (W): `min` is zero or negative (charging), `max` zero or positive.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PowerWindow {
    /// Most charging power, as a negative number.
    pub min: f64,
    /// Most discharging power.
    pub max: f64,
}

/// `room / rate`, where no room is always 0, also at a rate of 0 (mode *Off*).
fn time_limited(room: f64, rate: f64) -> f64 {
    if room <= 0.0 {
        0.0
    } else {
        room / rate
    }
}

impl BatterySpec {
    pub(crate) fn validate(&self) -> Result<(), SpecError> {
        positive("battery.cells", f64::from(self.cells))?;
        positive("battery.capacity_ah", self.capacity_ah)?;
        positive("battery.series_resistance", self.series_resistance)?;
        positive(
            "battery.polarisation_resistance",
            self.polarisation_resistance,
        )?;
        positive("battery.polarisation_time", self.polarisation_time)?;
        positive("battery.max_discharge_current", self.max_discharge_current)?;
        positive("battery.max_charge_current", self.max_charge_current)?;
        positive("battery.min_voltage", self.min_voltage)?;
        positive("battery.max_voltage", self.max_voltage)?;
        within("battery.min_charge", self.min_charge, 0.0, 1.0)?;
        within("battery.max_charge", self.max_charge, 0.0, 1.0)?;
        if self.min_voltage >= self.max_voltage {
            return Err(SpecError::EmptyRange {
                field: "battery voltage",
            });
        }
        if self.min_charge >= self.max_charge {
            return Err(SpecError::EmptyRange {
                field: "battery charge",
            });
        }
        self.validate_table()
    }

    fn validate_table(&self) -> Result<(), SpecError> {
        let table = &self.cell_table;
        let ends = table.first().is_some_and(|p| p.charge == 0.0)
            && table.last().is_some_and(|p| p.charge == 1.0);
        let values = table
            .iter()
            .all(|p| p.voltage.is_finite() && p.voltage > 0.0);
        let rising = table
            .windows(2)
            .all(|w| w[0].charge < w[1].charge && w[0].voltage <= w[1].voltage);
        if ends && values && rising {
            Ok(())
        } else {
            Err(SpecError::CellTable)
        }
    }

    /// Capacity in ampere seconds.
    #[must_use]
    pub fn capacity_as(&self) -> f64 {
        self.capacity_ah * 3600.0
    }

    /// Open-circuit voltage of the battery at `charge` (V), linear between the points of the cell table.
    #[must_use]
    pub fn open_circuit_voltage(&self, charge: f64) -> f64 {
        let charge = charge.clamp(0.0, 1.0);
        let cell = self
            .cell_table
            .windows(2)
            .find(|w| charge <= w[1].charge)
            .map_or(0.0, |w| {
                let share = (charge - w[0].charge) / (w[1].charge - w[0].charge);
                w[0].voltage + share * (w[1].voltage - w[0].voltage)
            });
        cell * f64::from(self.cells)
    }

    /// The terminal power allowed for the next `dt` seconds. `source` is the voltage behind the series resistance
    /// (`Uoc - Upol`). The cells, the terminal voltage and the charge window limit the current.
    #[must_use]
    pub fn power_window(
        &self,
        charge: f64,
        source: f64,
        mode: ConsumptionMode,
        dt: f64,
    ) -> PowerWindow {
        let r0 = self.series_resistance;
        let rate = mode.factor() * dt / self.capacity_as();
        let out = self
            .max_discharge_current
            .min((source - self.min_voltage) / r0)
            .min(source / (2.0 * r0))
            .min(time_limited(charge - self.min_charge, rate))
            .max(0.0);
        let back = self
            .max_charge_current
            .min((self.max_voltage - source) / r0)
            .min(time_limited(self.max_charge - charge, rate))
            .max(0.0);
        PowerWindow {
            min: -(source + r0 * back) * back,
            max: (source - r0 * out) * out,
        }
    }

    /// Current (A) at the terminal power `power` (W) behind the voltage `source`.
    #[must_use]
    pub fn current(&self, source: f64, power: f64) -> f64 {
        let root = (source * source - 4.0 * self.series_resistance * power)
            .max(0.0)
            .sqrt();
        let sum = source + root;
        if sum > 0.0 {
            2.0 * power / sum
        } else {
            0.0
        }
    }
}

#[cfg(test)]
#[path = "battery/tests/unit.rs"]
mod tests;
