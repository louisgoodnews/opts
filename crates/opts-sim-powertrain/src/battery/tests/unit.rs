//! Unit tests for `super` (`battery.rs`).

use super::*;
use crate::first_bus;

const DT: f64 = 1.0 / 64.0;

fn near(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} is not near {b}");
}

#[test]
fn open_circuit_voltage_follows_the_cell_table() {
    let battery = first_bus().battery;
    near(battery.open_circuit_voltage(0.6), 676.8, 1e-9);
    near(battery.open_circuit_voltage(0.3), 180.0 * 3.60, 1e-9);
    near(battery.open_circuit_voltage(0.0), 540.0, 1e-9);
    near(battery.open_circuit_voltage(2.0), 180.0 * 4.15, 1e-9);
}

#[test]
fn current_solves_the_terminal_power() {
    let battery = first_bus().battery;
    for power in [-150_000.0, -1.0, 0.0, 1.0, 8_000.0, 200_000.0] {
        let current = battery.current(676.8, power);
        let voltage = 676.8 - battery.series_resistance * current;
        near(voltage * current, power, 1e-6);
    }
}

#[test]
fn window_is_set_by_the_cell_currents_in_the_middle_of_the_charge() {
    let battery = first_bus().battery;
    let window = battery.power_window(0.6, 676.8, ConsumptionMode::Realistic, DT);
    near(window.max, (676.8 - 0.15 * 350.0) * 350.0, 1e-6);
    near(window.min, -(676.8 + 0.15 * 250.0) * 250.0, 1e-6);
}

#[test]
fn terminal_voltage_limits_the_current() {
    let battery = first_bus().battery;
    let low = battery.power_window(0.6, 510.0, ConsumptionMode::Realistic, DT);
    near(
        battery.current(510.0, low.max),
        (510.0 - 504.0) / 0.15,
        1e-6,
    );
    let high = battery.power_window(0.6, 750.0, ConsumptionMode::Realistic, DT);
    near(
        battery.current(750.0, high.min),
        -(756.0 - 750.0) / 0.15,
        1e-6,
    );
}

#[test]
fn empty_gives_nothing_and_full_takes_nothing_in_every_mode() {
    let battery = first_bus().battery;
    for mode in [
        ConsumptionMode::Off,
        ConsumptionMode::Realistic,
        ConsumptionMode::Accelerated,
    ] {
        let empty = battery.power_window(battery.min_charge, 620.0, mode, DT);
        assert_eq!(empty.max, 0.0, "{mode:?}");
        assert!(empty.min < 0.0, "{mode:?}");
        let full = battery.power_window(battery.max_charge, 735.0, mode, DT);
        assert_eq!(full.min, 0.0, "{mode:?}");
        assert!(full.max > 0.0, "{mode:?}");
    }
}
