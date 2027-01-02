//! First data set: a fictional 12 m bus.
//!
//! **All numbers are OPTS assumptions, not data of a real bus.**

use crate::{BatterySpec, BrakeSpec, CellPoint, DriveSpec, GearSpec, InverterSpec, MotorSpec};

/// Load of the auxiliaries of the first bus (W). OPTS assumption.
pub const FIRST_BUS_AUXILIARY_LOAD: f64 = 8_000.0;

/// Open-circuit voltage of a cell over the charge. OPTS assumption.
const CELL_TABLE: [(f64, f64); 7] = [
    (0.0, 3.00),
    (0.1, 3.45),
    (0.2, 3.55),
    (0.4, 3.65),
    (0.6, 3.76),
    (0.8, 3.92),
    (1.0, 4.15),
];

/// The electric drive of the fictional first bus. Every value is an OPTS assumption.
#[must_use]
pub fn first_bus() -> DriveSpec {
    DriveSpec {
        battery: BatterySpec {
            cells: 180,
            capacity_ah: 50.0,
            cell_table: CELL_TABLE
                .iter()
                .map(|&(charge, voltage)| CellPoint { charge, voltage })
                .collect(),
            series_resistance: 0.15,
            polarisation_resistance: 0.05,
            polarisation_time: 30.0,
            max_discharge_current: 350.0,
            max_charge_current: 250.0,
            min_voltage: 504.0,
            max_voltage: 756.0,
            min_charge: 0.1,
            max_charge: 0.95,
        },
        inverter: InverterSpec {
            max_current: 400.0,
            fixed_loss: 300.0,
            loss_per_ampere: 5.0,
        },
        motor: MotorSpec {
            pole_pairs: 4,
            flux_linkage: 0.5,
            inductance: 1.0e-3,
            resistance: 0.02,
            iron_loss: 0.02,
            torque_time: 0.05,
            rotor_inertia: 0.5,
        },
        gear: GearSpec {
            ratio: 10.0,
            efficiency: 0.96,
        },
        brake: BrakeSpec {
            release_share: 0.15,
            full_pedal_torque: 4_500.0,
            fade_speed: 10.0,
        },
    }
}
